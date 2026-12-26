//! Prove the submitted correction in original physical coordinates, never change it.
use super::super::sparse_linear_trial::{Entry, Retained};
use super::{D, E, G};
use std::collections::BTreeMap;
const MAX_N: usize = 4096;
const MAX_SLOT: usize = 131072;
const MAX_WORK: usize = 8_000_000;
type Row = BTreeMap<usize, D>;
pub struct Report {
    pub status: &'static str,
    pub why: &'static str,
    pub work: usize,
    pub peak: usize,
}
fn outside(v: f64) -> bool {
    !v.is_finite() || (v != 0. && !(f64::MIN_POSITIVE..=2.0f64.powi(250)).contains(&v.abs()))
}
fn slot(peak: &mut usize, v: usize, limit: usize) -> E<()> {
    *peak = (*peak).max(v);
    if v > limit { Err("Slots") } else { Ok(()) }
}
fn upto(v: f64) -> E<f64> {
    if !v.is_finite() || v < 0. {
        return Err("BoundRange");
    };
    let t = f64::from_bits(v.to_bits() + 1);
    if !t.is_finite() {
        Err("BoundRange")
    } else {
        Ok(t)
    }
}
fn add(a: f64, b: f64, g: &mut G) -> E<f64> {
    g.t(3)?;
    if a == 0. {
        Ok(b)
    } else if b == 0. {
        Ok(a)
    } else {
        upto(a + b)
    }
}
fn mul(a: f64, b: f64, g: &mut G) -> E<f64> {
    g.t(3)?;
    if a == 0. || b == 0. {
        Ok(0.)
    } else {
        upto(a * b)
    }
}
fn div(a: f64, b: f64, g: &mut G) -> E<f64> {
    g.t(4)?;
    if b <= 0. || !b.is_finite() {
        Err("BoundRange")
    } else if a == 0. {
        Ok(0.)
    } else {
        upto(a / b)
    }
}
fn upper(v: &D, g: &mut G) -> E<f64> {
    g.t(4 + v.w.len())?;
    if v.isz() {
        return Ok(0.);
    }
    let last = *v.w.last().unwrap();
    let bits = 64 * (v.w.len() - 1) + 64 - last.leading_zeros() as usize;
    let p = bits as i32 - 1 + v.e;
    if p > 1023 {
        return Err("BoundRange");
    }
    if p < -1022 {
        return Ok(f64::MIN_POSITIVE);
    }
    let m = if bits <= 53 {
        v.w[0] << (53 - bits)
    } else {
        let k = bits - 53;
        let i = k / 64;
        let s = k % 64;
        (v.w[i] >> s)
            | if s > 0 {
                v.w.get(i + 1).copied().unwrap_or(0) << (64 - s)
            } else {
                0
            }
    };
    let z = f64::from_bits(((p + 1023) as u64) << 52 | m & ((1u64 << 52) - 1));
    if bits > 53 { upto(z) } else { Ok(z) }
}
fn row_check(ad: &[Row], bb: &[D], x: &[D], g: &mut G) -> E<(Vec<D>, bool)> {
    let mut rr = Vec::with_capacity(bb.len());
    let mut ok = true;
    for (row, b) in ad.iter().zip(bb) {
        let mut z = b.clone();
        let mut den = b.abs();
        g.t(2 + row.len())?;
        for (j, v) in row {
            let d = v.mul(&x[*j], g)?;
            z = z.add(&d.neg(), g)?;
            den = den.add(&d.abs(), g)?
        }
        if !z.isz() {
            let fl =
                z.e + (z.w.len() as i32 - 1) * 64 + 63 - z.w.last().unwrap().leading_zeros() as i32;
            if !(-1022..=1023).contains(&fl) {
                return Err("OriginalResidualRange");
            }
            if row.len() == 1 || !z.abs().mul(&D::uint(1_000_000_000_000), g)?.le(&den, g)? {
                ok = false
            }
        }
        rr.push(z)
    }
    Ok((rr, ok))
}
fn rank_dd(ad: &[Row], g: &mut G) -> E<bool> {
    let n = ad.len();
    let mut rev = vec![vec![]; n];
    let mut pending = Vec::new();
    let mut marked = vec![false; n];
    g.t(3 * n)?;
    for (i, row) in ad.iter().enumerate() {
        let Some(diag) = row.get(&i) else {
            return Ok(false);
        };
        let d = diag.abs();
        let mut o = D::z();
        for (j, v) in row {
            g.t(2)?;
            if *j != i {
                o = o.add(&v.abs(), g)?;
                rev[*j].push(i)
            }
        }
        if !o.le(&d, g)? {
            return Ok(false);
        }
        if !d.le(&o, g)? {
            marked[i] = true;
            pending.push(i)
        }
    }
    while let Some(i) = pending.pop() {
        for &j in &rev[i] {
            g.t(2)?;
            if !marked[j] {
                marked[j] = true;
                pending.push(j)
            }
        }
    }
    Ok(marked.iter().all(|x| *x))
}
fn tri(f: &Retained, s: &[f64], v: &[f64], g: &mut G) -> E<Vec<f64>> {
    let n = s.len();
    let mut x = vec![0.; n];
    g.t(n)?;
    for i in 0..n {
        let mut a = div(v[i], s[i], g)?;
        for (&j, &w) in f.factors[i].range(..i) {
            let prod = mul(w.abs(), x[j], g)?;
            a = add(a, prod, g)?;
        }
        x[i] = a;
    }
    for i in (0..n).rev() {
        let mut a = x[i];
        for (&j, &w) in f.factors[i].range(i + 1..) {
            let prod = mul(w.abs(), x[j], g)?;
            a = add(a, prod, g)?;
        }
        x[i] = div(a, f.factors[i][&i].abs(), g)?;
    }
    Ok(x)
}
fn av(ff: &[Vec<(usize, f64)>], x: &[f64], g: &mut G) -> E<Vec<f64>> {
    ff.iter()
        .map(|row| {
            let mut s = 0.;
            for (j, v) in row {
                let q = mul(*v, x[*j], g)?;
                s = add(s, q, g)?;
            }
            Ok(s)
        })
        .collect()
}
fn exact_result(xx: &[D], y: &[D], g: &mut G, kind: &'static str) -> E<Outcome> {
    let mut pass = true;

    for (v, t) in xx.iter().zip(y) {
        let e = v.add(&t.neg(), g)?.abs();
        pass &= e.mul(&D::uint(10_000_000_000), g)?.le(&t.abs(), g)?;
        g.t(2 + e.w.len() + t.w.len())?;
    }
    Ok((if pass { "PROVED" } else { "REFUTED" }, kind))
}
type Outcome = (&'static str, &'static str);
#[allow(clippy::too_many_arguments)]
pub fn check(
    n: usize,
    a: &[Entry],
    b: &[f64],
    x: &[f64],
    scale: &[f64],
    f: &Retained,
    cost: usize,
    prior_slots: usize,
    cap: usize,
    slot_limit: usize,
) -> Report {
    let mut g = G {
        used: 0,
        limit: cap.min(MAX_WORK),
    };
    let mut peak = 0;
    let slot_limit = slot_limit.min(MAX_SLOT);
    let rr = (|| -> E<Outcome> {
        if n == 0
            || n > MAX_N
            || a.len() > MAX_SLOT
            || [
                b.len(),
                x.len(),
                scale.len(),
                f.row_old.len(),
                f.col_new.len(),
                f.factors.len(),
            ]
            .iter()
            .any(|v| *v != n)
        {
            return Err("Shape");
        }
        if cost > MAX_WORK || prior_slots > MAX_SLOT {
            return Err("PriorRange");
        }
        g.t(cost)?;
        g.t(10 * n + 4 * a.len())?;
        let nn = f
            .factors
            .iter()
            .try_fold(0usize, |s, r| s.checked_add(r.len()).ok_or("Slots"))?;
        // Live original stamped map/entry buffer, original-row dyadics, reverse
        // adjacency, retained LU, permutation/scale/work vectors and bounded
        // scratch. BTree entry/coordinate, vector element or dyadic = logical
        // slot; not allocator bytes. Defect entries are charged separately.
        let storage = 4 * a.len() + 2 * nn + 40 * n + 32;
        slot(&mut peak, prior_slots.max(storage), slot_limit)?;
        for p in [&f.row_old, &f.col_new] {
            let mut seen = vec![false; n];
            for &j in p {
                if j >= n || seen[j] {
                    return Err("Permutation");
                }
                seen[j] = true;
            }
        }
        if x.iter().chain(b).copied().any(outside) || scale.iter().any(|s| outside(*s) || *s <= 0.)
        {
            return Err("PhysicalRange");
        }
        let mut ad = vec![Row::new(); n];
        for &(i, j, v) in a {
            if outside(v) {
                return Err("PhysicalRange");
            }
            if v == 0. || i >= n || j >= n || ad[i].insert(j, D::cv(v)?).is_some() {
                return Err("Coordinate");
            }
        }
        let ds = |v: &[f64]| v.iter().map(|x| D::cv(*x)).collect::<E<Vec<D>>>();
        let xx = ds(x)?;
        let bb = ds(b)?;
        let (r, ok) = row_check(&ad, &bb, &xx, &mut g)?;
        if !ok {
            return Err("OriginalBackwardOrPin");
        }
        let rank = rank_dd(&ad, &mut g)?;
        let mut witness = None;
        {
            for k in [-1, 0, 12, 36] {
                g.t(10 * n)?;
                let y = if k < 0 {
                    xx.clone()
                } else {
                    let scale = 2.0f64.powi(k);
                    x.iter()
                        .map(|v| D::cv((v * scale).round_ties_even() / scale))
                        .collect::<E<Vec<_>>>()?
                };
                let (e, _) = row_check(&ad, &bb, &y, &mut g)?;
                if e.iter().all(D::isz) {
                    witness = Some(y);
                    break;
                }
            }
        }
        if rank && let Some(y) = &witness {
            return exact_result(&xx, y, &mut g, "WCDD+exact");
        }
        let s = f.row_old.iter().map(|i| scale[*i]).collect::<Vec<_>>();
        let mut total = 0;
        let mut ff = Vec::new();
        for (i, row) in f.factors.iter().enumerate() {
            g.t(2 + row.len())?;
            if row.get(&i).is_none_or(|v| *v == 0.)
                || row.iter().any(|(j, v)| *j >= n || outside(*v))
            {
                return Err("InvalidLU");
            }
        }
        for (i, lr) in f.factors.iter().enumerate() {
            let mut d = Row::new();
            slot(
                &mut peak,
                storage + total + 2 * ad[f.row_old[i]].len(),
                slot_limit,
            )?;
            for (j, v) in &ad[f.row_old[i]] {
                d.insert(f.col_new[*j], v.clone());
            }
            for (p, l) in std::iter::once((i, 1.)).chain(lr.range(..i).map(|(j, v)| (*j, *v))) {
                let sl = D::cv(s[i])?.mul(&D::cv(l)?, &mut g)?;
                for (&j, &u) in f.factors[p].range(p..) {
                    g.t(2)?;
                    let v = sl.mul(&D::cv(u)?, &mut g)?;
                    let old = d.remove(&j).unwrap_or_default();
                    let new = old.add(&v.neg(), &mut g)?;
                    if !new.isz() {
                        slot(&mut peak, storage + total + 2 * (d.len() + 1), slot_limit)?;
                        d.insert(j, new);
                    }
                }
            }
            total += d.len();
            slot(&mut peak, storage + total, slot_limit)?;
            let mut rr = Vec::with_capacity(d.len());
            for (j, v) in d {
                rr.push((j, upper(&v, &mut g)?))
            }
            ff.push(rr);
        }
        let mut t = vec![1.; n];
        let mut rho: f64 = 1.;
        for _ in 0..3 {
            let p = av(&ff, &t, &mut g)?;
            let z = tri(f, &s, &p, &mut g)?;
            rho = 0.;
            for (a, b) in z.iter().zip(&t) {
                rho = rho.max(div(*a, *b, &mut g)?);
            }
            if rho < 1. {
                break;
            }
            t = z.iter().map(|q| add(1., *q, &mut g)).collect::<E<_>>()?
        }
        if rho >= 1. {
            return Err("NoContraction");
        }
        if let Some(y) = &witness {
            return exact_result(&xx, y, &mut g, "SparseLU+exact");
        }
        let rr = f
            .row_old
            .iter()
            .map(|i| upper(&r[*i], &mut g))
            .collect::<E<Vec<_>>>()?;
        let c = tri(f, &s, &rr, &mut g)?;
        let mut mu: f64 = 0.;
        for (j, v) in c.iter().zip(&t) {
            mu = mu.max(div(*j, *v, &mut g)?)
        }
        let gap = if rho == 0. {
            1.
        } else {
            (1. - rho).next_down()
        };
        let z = div(mu, gap, &mut g)?;
        let mut w = t
            .iter()
            .map(|v| mul(*v, z, &mut g))
            .collect::<E<Vec<_>>>()?;
        for _ in 0..3 {
            let q = av(&ff, &w, &mut g)?;
            let y = rr
                .iter()
                .zip(q)
                .map(|(k, v)| add(*k, v, &mut g))
                .collect::<E<Vec<_>>>()?;
            let u = tri(f, &s, &y, &mut g)?;
            for (j, z) in w.iter_mut().zip(u) {
                *j = j.min(z)
            }
        }
        let mut pass = true;

        for (j, xxi) in xx.iter().enumerate() {
            let width = D::cv(w[f.col_new[j]])?;
            let lo = xxi.abs().add(&width.neg(), &mut g)?;
            pass &= width
                .mul(&D::uint(10_000_000_000), &mut g)?
                .le(&if lo.neg { D::z() } else { lo }, &mut g)?;
            g.t(2 + width.w.len())?;
        }
        Ok((
            if pass { "PROVED" } else { "UNPROVEN" },
            "SparseLU+enclosure",
        ))
    })();
    match rr {
        Ok((status, why)) => Report {
            status,
            why,
            work: g.used,
            peak,
        },
        Err(why) => Report {
            status: "UNPROVEN",
            why,
            work: g.used,
            peak,
        },
    }
}

/// Opt-in second *proof*, never a second solve. B6 must have already
/// validated the original residual, exact singleton equations, factor shape,
/// permutations and finite inputs. Work/shape/range/row refusals are terminal.
/// The candidate is not changed, even if the exact proof shows it is wrong.
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn adjudicate(
    original: Report,
    a: &[Entry],
    b: &[f64],
    x: &[f64],
    live: usize,
    cap: usize,
    slot_limit: usize,
) -> Report {
    if original.status != "UNPROVEN"
        || original.why != "SparseLU+enclosure"
        || b.is_empty()
        || b.len() > 5
        || x.len() != b.len()
    {
        return original;
    }
    let n = b.len();
    // Exact phase follows the completed enclosure: scratch from that phase
    // has been dropped. Dense temporary matrices are bounded by n<=5 and
    // belong only to determinant proof; never solve/return a replacement x.
    let slots = live + 3 * n * n + 24 * n + 32;
    let peak = original.peak.max(slots);
    let mut g = G {
        used: original.work,
        limit: cap.min(MAX_WORK),
    };
    let test = (|| -> E<bool> {
        if peak > slot_limit.min(MAX_SLOT) {
            return Err("Slots");
        }
        if g.used > g.limit {
            return Err("Work");
        }
        g.t(4 * n + 1)?;
        let (d, numer) = super::determinants(n, a, b, &mut g)?;
        super::forward(x, &d, &numer, &mut g)
    })();
    let (status, why) = match test {
        Ok(true) => ("PROVED", "SmallExact+determinants"),
        Ok(false) => ("REFUTED", "SmallExact+determinants"),
        Err(e) => ("UNPROVEN", e),
    };
    Report {
        status,
        why,
        work: g.used,
        peak,
    }
}
#[cfg(test)]
mod tests {
    use super::super::super::sparse_linear_trial::{Budget, retained};
    use super::*;
    #[test]
    fn excludes_leak_into_an_exact_zero_and_charges_exact_budget() {
        let a = [(0, 0, 2.), (0, 1, 1.), (1, 0, 1.), (1, 1, 2.)];
        let b = [1., 2.];
        let mut factor = Retained::default();
        let out = retained(2, &a, &b, Budget::default(), &mut factor).unwrap();
        let go = |x: &[f64], cap, slots| {
            check(
                2,
                &a,
                &b,
                x,
                &[1., 1.],
                &factor,
                out.work,
                out.peak_slots,
                cap,
                slots,
            )
        };
        let good = go(&[0., 1.], MAX_WORK, MAX_SLOT);
        assert_eq!((good.status, good.why), ("PROVED", "WCDD+exact"));
        assert_eq!(go(&[0., 1.], good.work, good.peak).status, "PROVED");
        assert_eq!(go(&[0., 1.], good.work - 1, good.peak).why, "Work");
        assert_eq!(go(&[0., 1.], good.work, good.peak - 1).why, "Slots");
        let leaked = go(&[2_f64.powi(-53), 1.], MAX_WORK, MAX_SLOT);
        assert_eq!((leaked.status, leaked.why), ("REFUTED", "WCDD+exact"));
    }
    #[test]
    fn exact_decision_preserves_zero_and_checks_relative_boundary_without_a_floor() {
        let h = 2f64.powi(-20);
        let a = [(0, 0, 1.), (0, 1, 1.), (1, 0, 1.), (1, 1, 1. + h)];
        let b = [2e10, 2e10 + 1e10 * h];
        let mut f = Retained::default();
        let fcost = retained(2, &a, &b, Budget::default(), &mut f).unwrap();
        let live = fcost.peak_slots + 28 + 2 * a.len();
        let go = |x: &[f64], cap, slots| {
            let orig = check(2, &a, &b, x, &[1., 1.], &f, fcost.work, live, cap, slots);
            let first = (orig.status, orig.why);
            (first, adjudicate(orig, &a, &b, x, live, cap, slots))
        };
        let x = [1e10 + 1., 1e10 - 1.];
        let (first, yes) = go(&x, MAX_WORK, MAX_SLOT);
        assert_eq!(first, ("UNPROVEN", "SparseLU+enclosure"));
        assert_eq!((yes.status, yes.why), ("PROVED", "SmallExact+determinants"));
        let (_, no) = go(&[x[0].next_up(), x[1]], MAX_WORK, MAX_SLOT);
        assert_eq!((no.status, no.why), ("REFUTED", "SmallExact+determinants"));
        assert_eq!(go(&x, yes.work, yes.peak).1.status, "PROVED");
        assert_eq!(go(&x, yes.work - 1, yes.peak).1.why, "Work");
        assert_eq!(go(&x, yes.work, yes.peak - 1).1.why, "Slots");
        let a = [(0, 0, 2.), (0, 1, 1.), (1, 0, 1.), (1, 1, 2.)];
        let b = [1., 2.];
        let mut g = G {
            limit: MAX_WORK,
            used: 0,
        };
        let (d, nums) = super::super::determinants(2, &a, &b, &mut g).unwrap();
        assert!(super::super::forward(&[0., 1.], &d, &nums, &mut g).unwrap());
        assert!(!super::super::forward(&[f64::MIN_POSITIVE, 1.], &d, &nums, &mut g).unwrap());
    }
    #[test]
    fn invalid_permutation_singular_or_failed_pin_never_promoted() {
        let a = [(0, 0, 1.), (0, 1, 1.), (1, 0, 1.), (1, 1, 2.)];
        let b = [1., 1.];
        let x = [1., 0.];
        let mut f = Retained::default();
        let v = retained(2, &a, &b, Budget::default(), &mut f).unwrap();
        for map in [vec![1, 1], vec![2, 0]] {
            f.row_old = map;
            let r = check(2, &a, &b, &x, &[1., 1.], &f, v.work, 8, MAX_WORK, MAX_SLOT);
            assert_eq!(r.why, "Permutation");
            let s = adjudicate(r, &a, &b, &x, 8, MAX_WORK, MAX_SLOT);
            assert_eq!((s.status, s.why), ("UNPROVEN", "Permutation"));
        }
        let a = [(0, 0, 1.), (1, 1, 1.)];
        let b = [1., 1.];
        let x = [1f64.next_up(), 1.];
        let mut f = Retained::default();
        let v = retained(2, &a, &b, Budget::default(), &mut f).unwrap();
        let r = check(2, &a, &b, &x, &[1., 1.], &f, v.work, 8, MAX_WORK, MAX_SLOT);
        assert_eq!(r.why, "OriginalBackwardOrPin");
        let s = adjudicate(r, &a, &b, &x, 8, MAX_WORK, MAX_SLOT);
        assert_eq!((s.status, s.why), ("UNPROVEN", "OriginalBackwardOrPin"));
    }
    #[test]
    fn inconsistent_but_bijective_factor_map_does_not_authorize_second_proof() {
        let h = 2f64.powi(-20);
        let a = [(0, 0, 1.), (0, 1, 1.), (1, 0, 1.), (1, 1, 1. + h)];
        let b = [2e10, 2e10 + 1e10 * h];
        let x = [1e10 + 1., 1e10 - 1.];
        let mut f = Retained::default();
        let v = retained(2, &a, &b, Budget::default(), &mut f).unwrap();
        f.row_old.swap(0, 1);
        let r = check(2, &a, &b, &x, &[1., 1.], &f, v.work, 40, MAX_WORK, MAX_SLOT);
        assert_eq!((r.status, r.why), ("UNPROVEN", "NoContraction"));
        let used = r.work;
        let r = adjudicate(r, &a, &b, &x, 40, MAX_WORK, MAX_SLOT);
        assert_eq!(
            (r.status, r.why, r.work),
            ("UNPROVEN", "NoContraction", used)
        );
    }
    #[test]
    fn six_dimensional_unproven_remains_unproven_even_if_small_subblock() {
        let h = 2f64.powi(-20);
        let mut a = vec![(0, 0, 1.), (0, 1, 1.), (1, 0, 1.), (1, 1, 1. + h)];
        for j in 2..6 {
            a.push((j, j, 1.));
        }
        let b = [2e10, 2e10 + 1e10 * h, 1., 1., 1., 1.];
        let x = [1e10 + 1., 1e10 - 1., 1., 1., 1., 1.];
        let mut f = Retained::default();
        let v = retained(6, &a, &b, Budget::default(), &mut f).unwrap();
        let r = check(6, &a, &b, &x, &[1.; 6], &f, v.work, 50, MAX_WORK, MAX_SLOT);
        assert_eq!((r.status, r.why), ("UNPROVEN", "SparseLU+enclosure"));
        let used = r.work;
        let s = adjudicate(r, &a, &b, &x, 50, MAX_WORK, MAX_SLOT);
        assert_eq!(
            (s.status, s.why, s.work),
            ("UNPROVEN", "SparseLU+enclosure", used)
        );
    }
}
