//! Research-only solver audit on original binary64 rows; independent exact determinant certificate.
//! Never a generic dense fallback. Compute at most one correction from the primary factors.
#[path = "certificate.rs"]
pub(super) mod certificate;
use super::sparse_linear_trial::{Entry, Retained};
use crate::portable_float::PortableFloat;
use std::cmp::Ordering;
type E<T> = Result<T, &'static str>;
const WORDS: usize = 64;
struct G {
    used: usize,
    limit: usize,
}
impl G {
    fn t(&mut self, n: usize) -> E<()> {
        if n > self.limit.saturating_sub(self.used) {
            return Err("Work");
        }
        self.used += n;
        Ok(())
    }
}
#[derive(Clone, Default, Debug)]
struct D {
    neg: bool,
    e: i32,
    w: Vec<u64>,
}
impl D {
    fn z() -> Self {
        Self::default()
    }
    fn isz(&self) -> bool {
        self.w.is_empty()
    }
    fn uint(v: u64) -> Self {
        if v == 0 {
            Self::z()
        } else {
            Self {
                neg: false,
                e: 0,
                w: vec![v],
            }
        }
    }
    fn cv(v: f64) -> E<Self> {
        if !v.is_finite() {
            return Err("Range");
        }
        if v == 0. {
            return Ok(Self::z());
        }
        let b = v.to_bits();
        let ex = ((b >> 52) & 2047) as i32;
        let mut m = b & ((1 << 52) - 1);
        let e = if ex == 0 {
            -1074
        } else {
            m |= 1 << 52;
            ex - 1075
        };
        let s = m.trailing_zeros();
        Ok(Self {
            neg: v < 0.,
            e: e + s as i32,
            w: vec![m >> s],
        })
    }
    fn abs(&self) -> Self {
        let mut z = self.clone();
        z.neg = false;
        z
    }
    fn neg(&self) -> Self {
        let mut z = self.clone();
        if !z.isz() {
            z.neg = !z.neg;
        }
        z
    }
    fn trimmed(mut self) -> Self {
        while self.w.last() == Some(&0) {
            self.w.pop();
        }
        if self.w.is_empty() {
            return Self::z();
        }
        let p = self.w.iter().position(|v| *v != 0).unwrap();
        if p > 0 {
            self.w.drain(..p);
            self.e += p as i32 * 64;
        }
        let bits = self.w[0].trailing_zeros();
        if bits > 0 {
            for i in 0..self.w.len() {
                let hi = self.w.get(i + 1).copied().unwrap_or(0);
                self.w[i] = self.w[i] >> bits | hi << (64 - bits);
            }
            if self.w.last() == Some(&0) {
                self.w.pop();
            }
            self.e += bits as i32;
        }
        self
    }
    fn aligned(&self, e: i32) -> E<Vec<u64>> {
        let s = (self.e - e) as usize;
        let k = s / 64;
        let z = s % 64;
        let n = k + self.w.len() + usize::from(z != 0);
        if n > WORDS {
            return Err("Bits");
        }
        let mut w = vec![0; n];
        for (i, v) in self.w.iter().enumerate() {
            w[k + i] |= v << z;
            if z != 0 {
                w[k + i + 1] |= v >> (64 - z);
            }
        }
        if w.last() == Some(&0) {
            w.pop();
        }
        Ok(w)
    }
    fn add(&self, b: &Self, g: &mut G) -> E<Self> {
        g.t(2 + self.w.len() + b.w.len())?;
        if self.isz() {
            return Ok(b.clone());
        }
        if b.isz() {
            return Ok(self.clone());
        }
        let e = self.e.min(b.e);
        let len = ((self.e - e) as usize / 64 + self.w.len() + 1)
            .max((b.e - e) as usize / 64 + b.w.len() + 1);
        g.t(5 * len)?;
        let mut a = self.aligned(e)?;
        let mut c = b.aligned(e)?;
        let mut sign = self.neg;
        if sign == b.neg {
            a.resize(a.len().max(c.len()), 0);
            let mut carry = false;
            for (i, v) in a.iter_mut().enumerate() {
                let (u, k) = v.overflowing_add(c.get(i).copied().unwrap_or(0));
                let (u, j) = u.overflowing_add(u64::from(carry));
                *v = u;
                carry = k || j;
            }
            if carry {
                if a.len() >= WORDS {
                    return Err("Bits");
                }
                a.push(1);
            }
        } else {
            if a.len()
                .cmp(&c.len())
                .then_with(|| a.iter().rev().cmp(c.iter().rev()))
                == Ordering::Less
            {
                std::mem::swap(&mut a, &mut c);
                sign = b.neg;
            }
            let mut borrow = false;
            for (i, v) in a.iter_mut().enumerate() {
                let (u, k) = v.overflowing_sub(c.get(i).copied().unwrap_or(0));
                let (u, j) = u.overflowing_sub(u64::from(borrow));
                *v = u;
                borrow = k || j;
            }
            if borrow {
                return Err("Internal");
            }
        }
        Ok(Self { neg: sign, e, w: a }.trimmed())
    }
    fn mul(&self, b: &Self, g: &mut G) -> E<Self> {
        g.t(1)?;
        if self.isz() || b.isz() {
            return Ok(Self::z());
        }
        let n = self.w.len() + b.w.len();
        if n > WORDS {
            return Err("Bits");
        }
        g.t(3 * n + 2 * self.w.len() * b.w.len())?;
        let mut w = vec![0; n];
        for (i, &a) in self.w.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &d) in b.w.iter().enumerate() {
                let p = (a as u128) * (d as u128) + w[i + j] as u128 + carry;
                w[i + j] = p as u64;
                carry = p >> 64;
            }
            w[i + b.w.len()] = carry as u64;
        }
        Ok(Self {
            neg: self.neg != b.neg,
            e: self.e + b.e,
            w,
        }
        .trimmed())
    }
    fn le(&self, b: &Self, g: &mut G) -> E<bool> {
        let v = self.add(&b.neg(), g)?;
        Ok(v.neg || v.isz())
    }
}
fn dsum(a: &D, b: &D, minus: bool, g: &mut G) -> E<D> {
    a.add(&if minus { b.neg() } else { b.clone() }, g)
}
fn det(m: &[Vec<D>], i: usize, mask: u8, g: &mut G) -> E<D> {
    if i == m.len() {
        return Ok(D::uint(1));
    }
    let mut d = D::z();
    let mut neg = false;
    for (j, v) in m[i].iter().enumerate() {
        g.t(1)?;
        let bit = 1 << j;
        if mask & bit == 0 {
            continue;
        }
        if !v.isz() {
            let t = det(m, i + 1, mask ^ bit, g)?;
            let z = v.mul(&t, g)?;
            d = dsum(&d, &z, neg, g)?;
        }
        neg = !neg;
    }
    Ok(d)
}
fn determinants(n: usize, a: &[Entry], b: &[f64], g: &mut G) -> E<(D, Vec<D>)> {
    let mut m = vec![vec![D::z(); n]; n];
    let mut seen = vec![false; n * n];
    g.t(2 * n * n + a.len())?;
    for &(i, j, v) in a {
        if i >= n || j >= n || v == 0. || seen[i * n + j] {
            return Err("Coordinates");
        }
        seen[i * n + j] = true;
        m[i][j] = D::cv(v)?;
    }
    let mask = (1 << n) - 1;
    let d = det(&m, 0, mask, g)?;
    if d.isz() {
        return Err("Rank");
    }
    let mut numer = Vec::with_capacity(n);
    for j in 0..n {
        let mut t = m.clone();
        g.t(n * n + n)?;
        for i in 0..n {
            t[i][j] = D::cv(b[i])?;
        }
        numer.push(det(&t, 0, mask, g)?);
    }
    Ok((d, numer))
}
fn forward(x: &[f64], d: &D, nums: &[D], g: &mut G) -> E<bool> {
    let mut good = true;
    for (v, k) in x.iter().zip(nums) {
        let t = D::cv(*v)?
            .mul(d, g)?
            .add(&k.neg(), g)?
            .abs()
            .mul(&D::uint(10_000_000_000), g)?;
        good &= t.le(&k.abs(), g)?;
    }
    Ok(good)
}
fn rows(a: &[Entry], b: &[D], x: &[f64], g: &mut G) -> E<Vec<D>> {
    let mut r = b.to_vec();
    let mut den = b.iter().map(D::abs).collect::<Vec<_>>();
    let mut count = vec![0; b.len()];
    g.t(4 * b.len() + 2 * a.len())?;
    for &(i, j, v) in a {
        if i >= r.len() || j >= x.len() {
            return Err("Coordinates");
        }
        let t = D::cv(v)?.mul(&D::cv(x[j])?, g)?;
        r[i] = r[i].add(&t.neg(), g)?;
        den[i] = den[i].add(&t.abs(), g)?;
        count[i] += 1;
    }
    for i in 0..b.len() {
        if !r[i].isz() {
            let floor = r[i].e + (r[i].w.len() as i32 - 1) * 64 + 63
                - r[i].w.last().unwrap().leading_zeros() as i32;
            if !(-1022..=1023).contains(&floor) {
                return Err("ResidualRange");
            }
            if count[i] == 1
                || !r[i]
                    .abs()
                    .mul(&D::uint(1_000_000_000_000), g)?
                    .le(&den[i], g)?
            {
                return Err("Residual");
            }
        }
    }
    Ok(r)
}
fn ok_small(v: f64, exact_zero: bool) -> E<f64> {
    if (v == 0. && exact_zero) || (2f64.powi(-250)..=2f64.powi(250)).contains(&v.abs()) {
        Ok(v)
    } else {
        Err("AuxRange")
    }
}
fn fma(a: f64, b: f64, c: f64, g: &mut G) -> E<f64> {
    g.t(2)?;
    let v = a.fused_add(b, c);
    if v.abs() == 2f64.powi(-250) || v.abs() == 2f64.powi(250) {
        let truth = D::cv(a)?.mul(&D::cv(b)?, g)?.add(&D::cv(c)?, g)?.abs();
        if !D::cv(2f64.powi(-250))?.le(&truth, g)? || !truth.le(&D::cv(2f64.powi(250))?, g)? {
            return Err("AuxRange");
        }
    }
    let z = if v != 0. {
        false
    } else if a == 0. || b == 0. {
        c == 0.
    } else {
        D::cv(a)?.mul(&D::cv(b)?, g)?.add(&D::cv(c)?, g)?.isz()
    };
    ok_small(v, z)
}
// Nearest-even binary64 rounding of an exact signed dyadic residual / positive binary64 scale.
// Binary search uses exact products + compares, never rounds r before division; conservative range guard.
fn quotient(v: &D, scale: f64, g: &mut G) -> E<f64> {
    if v.isz() {
        return Ok(0.);
    }
    let u = v.abs();
    let b = D::cv(scale)?;
    if scale <= 0. {
        return Err("Scale");
    }
    let min = 2f64.powi(-250);
    let max = 2f64.powi(250);
    if !D::cv(min)?.le(&u, g)? || !u.le(&D::cv(max)?, g)? {
        return Err("AuxRange");
    }
    let mut l = min.to_bits();
    let mut h = max.to_bits();
    if !D::cv(min)?.mul(&b, g)?.le(&u, g)? || !u.le(&D::cv(max)?.mul(&b, g)?, g)? {
        return Err("AuxRange");
    }
    while h - l > 1 {
        let m = l + (h - l) / 2;
        let t = D::cv(f64::from_bits(m))?.mul(&b, g)?;
        if t.le(&u, g)? {
            l = m;
        } else {
            h = m;
        }
    }
    let twice = u.mul(&D::uint(2), g)?;
    let mid = D::cv(f64::from_bits(l))?
        .add(&D::cv(f64::from_bits(h))?, g)?
        .mul(&b, g)?;
    let delta = twice.add(&mid.neg(), g)?;
    let pick = if delta.neg || (delta.isz() && l.is_multiple_of(2)) {
        l
    } else {
        h
    };
    Ok(if v.neg {
        -f64::from_bits(pick)
    } else {
        f64::from_bits(pick)
    })
}
fn audit1(
    a: &[Entry],
    b: &[f64],
    x: &[f64],
    keep: &Retained,
    ro: &[usize],
    co: &[usize],
    g: &mut G,
) -> E<(Vec<f64>, bool)> {
    let n = b.len();
    if n == 0 || n > 5 || x.len() != n || ro.len() != n || co.len() != n || keep.factors.len() != n
    {
        return Err("Scope");
    }
    g.t(8 * n + 2 * a.len())?;
    if b.iter()
        .chain(x)
        .chain(a.iter().map(|q| &q.2))
        .any(|v| *v != 0. && !(f64::MIN_POSITIVE..=2f64.powi(250)).contains(&v.abs()))
    {
        return Err("OriginalRange");
    }
    let bb = b.iter().map(|v| D::cv(*v)).collect::<E<Vec<_>>>()?;
    let r = rows(a, &bb, x, g)?;
    let (d, nums) = determinants(n, a, b, g)?;
    if forward(x, &d, &nums, g)? {
        return Ok((x.to_vec(), false));
    }
    let mut scale = vec![0f64; n];
    for &(i, _, v) in a {
        scale[i] = scale[i].max(v.abs());
    }
    let mut y = Vec::new();
    for (i, s) in scale.iter().enumerate() {
        y.push(quotient(&r[i], *s, g)?);
    }
    let mut u = keep.row_old.iter().map(|i| y[ro[*i]]).collect::<Vec<_>>();
    let mut z = vec![0.; n];
    for (i, row) in keep.factors.iter().enumerate() {
        for (&j, &m) in row.range(..i) {
            u[i] = fma(-m, u[j], u[i], g)?;
        }
    }
    for (i, row) in keep.factors.iter().enumerate().rev() {
        let mut v = u[i];
        for (&j, &p) in row.range(i + 1..) {
            v = fma(-p, z[j], v, g)?;
        }
        let p = row[&i];
        if p == 0. {
            return Err("AuxRange");
        }
        g.t(1)?;
        z[i] = ok_small(v / p, v == 0.)?;
        if z[i].abs() == 2f64.powi(-250) || z[i].abs() == 2f64.powi(250) {
            let truth = D::cv(v.abs())?;
            let denom = D::cv(p.abs())?;
            if !D::cv(2f64.powi(-250))?.mul(&denom, g)?.le(&truth, g)?
                || !truth.le(&D::cv(2f64.powi(250))?.mul(&denom, g)?, g)?
            {
                return Err("AuxRange");
            }
        }
    }
    let mut delta = vec![0.; n];
    for (j, &i) in co.iter().enumerate() {
        delta[i] = z[keep.col_new[j]];
    }
    rows(a, &r, &delta, g).map_err(|x| {
        if x == "Residual" {
            "OriginalAuxResidual"
        } else {
            x
        }
    })?;
    let aa = a
        .iter()
        .map(|&(i, j, v)| (i, j, v / scale[i]))
        .collect::<Vec<_>>();
    let yy = y.iter().map(|v| D::cv(*v)).collect::<E<Vec<_>>>()?;
    rows(&aa, &yy, &delta, g).map_err(|x| {
        if x == "Residual" {
            "NormalizedAuxResidual"
        } else {
            x
        }
    })?;
    let mut v = Vec::new();
    for (&p, &q) in x.iter().zip(&delta) {
        v.push(fma(1., p, q, g)?);
    }
    rows(a, &bb, &v, g)?;
    if forward(&v, &d, &nums, g)? {
        Ok((v, true))
    } else {
        Err("ForwardUnprovedAfterOne")
    }
}
pub(super) fn audit(
    a: &[Entry],
    b: &[f64],
    x: &[f64],
    keep: &Retained,
    ro: &[usize],
    co: &[usize],
    limit: usize,
) -> Result<(Vec<f64>, usize, bool), (&'static str, usize)> {
    let mut g = G { used: 0, limit };
    match audit1(a, b, x, keep, ro, co, &mut g) {
        Ok((z, changed)) => Ok((z, g.used, changed)),
        Err(e) => Err((e, g.used)),
    }
}

#[cfg(test)]
mod tests {
    use super::super::sparse_linear_trial::{self, Budget};
    use super::*;
    fn g() -> G {
        G {
            used: 0,
            limit: 8_000_000,
        }
    }
    #[test]
    fn rounding_onto_aux_boundary_is_not_a_free_pass() {
        let mut u = g();
        let l = 2f64.powi(-250);
        let h = 2f64.powi(250);
        assert_eq!(fma(1., l, -l * 2f64.powi(-55), &mut u), Err("AuxRange"));
        assert_eq!(fma(1., h, h * 2f64.powi(-55), &mut u), Err("AuxRange"));
        assert_eq!(fma(1., l, 0., &mut u), Ok(l));
        assert_eq!(fma(1., h, 0., &mut u), Ok(h));
    }
    #[test]
    fn quotient_matches_round_to_even_ties_and_sign() {
        let mut u = g();
        let a = D::cv(1.).unwrap();
        let h = D::cv(2f64.powi(-53)).unwrap();
        let m = a.add(&h, &mut u).unwrap();
        assert_eq!(quotient(&m, 1., &mut u), Ok(1.));
        let l = f64::from_bits(1f64.to_bits() + 1);
        let m = D::cv(l).unwrap().add(&h, &mut u).unwrap();
        let up = f64::from_bits(l.to_bits() + 1);
        assert_eq!(quotient(&m, 1., &mut u), Ok(up));
        assert_eq!(quotient(&m.neg(), 1., &mut u), Ok(-up));
        assert_eq!(
            quotient(&D::cv(2f64.powi(-251)).unwrap(), 1., &mut u),
            Err("AuxRange")
        );
    }
    #[test]
    fn exact_rank_controls_and_perturbed_zero() {
        let mut u = g();
        let a = [(0, 0, 1.), (0, 1, 1.), (1, 0, 2.), (1, 1, 2.)];
        assert_eq!(determinants(2, &a, &[2., 4.], &mut u).unwrap_err(), "Rank");
        let (a, b) = ([(0, 0, 1.), (1, 1, 1.)], [1., 0.]);
        let (d, h) = determinants(2, &a, &b, &mut u).unwrap();
        assert!(!forward(&[1., 2f64.powi(-100)], &d, &h, &mut u).unwrap());
    }
    #[test]
    fn budget_exactness_and_both_permutations() {
        let a = [(0, 0, 2.), (0, 1, 1.), (1, 0, 1.), (1, 1, 3.)];
        let b = [4., 7.];
        let mut m = Retained::default();
        let ans = sparse_linear_trial::retained(2, &a, &b, Budget::default(), &mut m).unwrap();
        let o = [0, 1];
        let res = audit(&a, &b, &ans.x, &m, &o, &o, 8_000_000).unwrap();
        assert!(!res.2);
        assert!(audit(&a, &b, &ans.x, &m, &o, &o, res.1).is_ok());
        assert_eq!(
            audit(&a, &b, &ans.x, &m, &o, &o, res.1 - 1).unwrap_err().0,
            "Work"
        );
        // Demanding forward accuracy with a tiny original error requires exact RHS and undoing row AND column reorder.
        // Normalization itself can alter truth even for an accurate solve, as the full CLI BJT fixture demonstrates.
        let a = [
            (0, 0, 1.),
            (0, 1, 1.),
            (1, 0, 1.),
            (1, 1, 1. + 2f64.powi(-28)),
        ];
        let b = [2., 2. + 2f64.powi(-28)];
        let xx = [1. + 2f64.powi(-18), 1. - 2f64.powi(-18)];
        let rw = [1, 0];
        let cl = [1, 0];
        let t = 1. + 2f64.powi(-28);
        let aa = a.map(|(i, j, v)| (1 - i, 1 - j, v / if i == 1 { t } else { 1. }));
        let rb = [b[1] / t, b[0]];
        let mut k = Retained::default();
        sparse_linear_trial::retained(2, &aa, &rb, Budget::default(), &mut k).unwrap();
        let res = audit(&a, &b, &xx, &k, &rw, &cl, 8_000_000);
        let (z, w, changed) = res.unwrap();
        assert!(changed && z.iter().all(|v| (v - 1.).abs() <= 1e-10));
        assert!(audit(&a, &b, &xx, &k, &rw, &cl, w).is_ok());
        assert_eq!(
            audit(&a, &b, &xx, &k, &rw, &cl, w - 1).unwrap_err().0,
            "Work"
        );
        let mut broken = k;
        for row in &mut broken.factors {
            for v in row.values_mut() {
                *v = 0.;
            }
        }
        assert_eq!(
            audit(&a, &b, &xx, &broken, &rw, &cl, 8_000_000)
                .unwrap_err()
                .0,
            "AuxRange"
        );
    }
}
