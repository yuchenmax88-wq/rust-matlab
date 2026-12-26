//! Native script square solves: check original rows when LU growth threatens
//! all working precision or normalization erases a nonzero input.
use super::{
    Matrix, WORK,
    contraction::{Grid, ceil_log, coeff},
};
use crate::{
    Result,
    dyadic::{Bins, add_product, parts},
};
pub(super) struct Meter {
    left: usize,
}
impl Meter {
    fn pay(&mut self, n: usize) -> Result<()> {
        self.left = self.left.checked_sub(n).ok_or(
            "high-growth square solve: original verification/recovery work budget exhausted",
        )?;
        Ok(())
    }
}
pub(super) fn rook(a: &Matrix, k: usize, fuel: &mut Meter) -> Result<(usize, usize)> {
    let n = a.rows;
    let mut j = k;
    loop {
        fuel.pay(2 * (n - k))?;
        let mut i = k;
        for r in k + 1..n {
            if a[(r, j)].abs() > a[(i, j)].abs() {
                i = r;
            }
        }
        let mut c = j;
        for s in k..n {
            if a[(i, s)].abs() > a[(i, c)].abs() {
                c = s;
            }
        }
        if c == j {
            return Ok((i, j));
        }
        j = c;
    }
}
fn fixed(n: usize, p: usize) -> usize {
    // Trailing coefficient updates, RHS updates and back substitution; reserve
    // for per-entry normalization, pivot/growth, swaps and output permutation.
    n * (n - 1) * (2 * n - 1) / 6 + n * (n - 1) * p + 6 * n * n + 7 * n * p
}
impl Matrix {
    // Called only with an original tall complex matrix expanded in numeric.rs.
    pub(crate) fn solve_complex_tall(&self, b: &Self) -> Result<Self> {
        self.solve_with_rhs(b, None, None, Some(super::projection::Domain::ComplexBlock))
    }
    pub(crate) fn solve_script(&self, b: &Self) -> Result<Self> {
        let n = self.rows;
        if n > 1 && self.cols == 1 {
            return self.project_line(b);
        }
        if n > self.cols {
            return self.solve_with_rhs(b, None, None, Some(super::projection::Domain::Real));
        }
        if n == 1 || n != self.cols {
            return self.solve(b);
        }
        let mut alarm = false;
        let first = self.solve_inner(b, Some(&mut alarm), None)?;
        if !alarm {
            return Ok(first);
        }
        let p = b.cols;
        let cap = (n * n * (n + p)).min(WORK);
        let mut meter = Meter {
            left: cap.saturating_sub(fixed(n, p)),
        };
        if checked(self, b, &first, &mut meter)? {
            return Ok(first);
        }
        drop(first);
        meter.pay(fixed(n, p))?;
        let next = self.solve_inner(b, None, Some(&mut meter))?;
        if checked(self, b, &next, &mut meter)? {
            Ok(next)
        } else {
            Err("high-growth square solve failed original row backward error check".into())
        }
    }
}
fn scaled(x: f64, lo: usize) -> i128 {
    let (n, m) = coeff(x, lo);
    if n { -(m as i128) } else { m as i128 }
}
struct Compact {
    a: Vec<i128>,
    x: Vec<i128>,
    b: Vec<i128>,
    ap: usize,
    bp: usize,
}
fn packed(a: &Matrix, b: &Matrix, x: &Matrix) -> Option<Compact> {
    let (ag, bg, xg) = (Grid::of(a), Grid::of(b), Grid::of(x));
    let pg = ag.times(xg);
    let bg2 = if bg.hi == 0 {
        bg
    } else {
        Grid {
            lo: bg.lo + 1074,
            hi: bg.hi + 1074,
        }
    };
    let g = pg.union(bg2);
    if g.hi == 0 || g.width() + ceil_log(a.cols + 1) > 126 || ag.width() > 126 || xg.width() > 126 {
        return None;
    }
    Some(Compact {
        a: a.data.iter().map(|&v| scaled(v, ag.lo)).collect(),
        x: x.data.iter().map(|&v| scaled(v, xg.lo)).collect(),
        b: b.data.iter().map(|&v| scaled(v, bg.lo)).collect(),
        ap: if pg.hi == 0 { 0 } else { pg.lo - g.lo },
        bp: if bg2.hi == 0 { 0 } else { bg2.lo - g.lo },
    })
}
fn checked(a: &Matrix, b: &Matrix, x: &Matrix, meter: &mut Meter) -> Result<bool> {
    let n = a.rows;
    let p = b.cols;
    meter.pay(3 * (n * n + 2 * n * p))?;
    let ar: Vec<Vec<_>> = a
        .data
        .chunks(n)
        .map(|r| {
            r.iter()
                .enumerate()
                .filter_map(|(k, &v)| (v != 0.).then_some(k))
                .collect()
        })
        .collect();
    let xc: Vec<Vec<_>> = (0..p)
        .map(|j| (0..n).filter(|&k| x[(k, j)] != 0.).collect())
        .collect();
    let short = packed(a, b, x);
    let updates = p >= 3 && short.is_some();
    let mut prev = vec![(0i128, 0u128); if updates { p } else { 0 }];
    for (i, row) in ar.iter().enumerate() {
        let changed = if updates && i != 0 {
            meter.pay(n)?;
            Some(
                (0..n)
                    .filter(|&k| a[(i, k)] != a[(i - 1, k)])
                    .collect::<Vec<_>>(),
            )
        } else {
            None
        };
        for (j, col) in xc.iter().enumerate() {
            let keys = if row.len() <= col.len() { row } else { col };
            if let Some(c) = &short {
                let changed = changed.as_ref().filter(|v| 2 * v.len() < keys.len());
                let (mut sum, mut norm) = if changed.is_some() { prev[j] } else { (0, 0) };
                if let Some(v) = changed {
                    meter.pay(2 * v.len() + 1)?;
                    // Other coordinates are exactly unchanged. Remove each old term before
                    // adding its replacement: each partial lies in the same proved word bound.
                    for &k in v {
                        let q = c.x[k * p + j];
                        let old = (c.a[(i - 1) * n + k] * q) << c.ap;
                        let new = (c.a[i * n + k] * q) << c.ap;
                        sum -= old;
                        sum += new;
                        norm -= old.unsigned_abs();
                        norm += new.unsigned_abs();
                    }
                } else {
                    meter.pay(keys.len() + 1)?;
                    for &k in keys {
                        let v = (c.a[i * n + k] * c.x[k * p + j]) << c.ap;
                        sum += v;
                        norm += v.unsigned_abs();
                    }
                }
                if updates {
                    prev[j] = (sum, norm);
                }
                let y = c.b[i * p + j] << c.bp;
                let den = norm + y.unsigned_abs();
                let bound =
                    (den >> 48) * (n as u128) + (((den & ((1 << 48) - 1)) * (n as u128)) >> 48);
                if (sum - y).unsigned_abs() > bound {
                    return Ok(false);
                }
            } else {
                meter.pay(keys.len() + 1 + 3 * 67)?;
                let mut acc = Bins::<67>::default();
                let (sn, bv, be) = parts(b[(i, j)]);
                add_product(acc.side(!sn), be + 1074, u128::from(bv));
                for &k in keys {
                    let (s, v, e) = parts(a[(i, k)]);
                    let (t, w, f) = parts(x[(k, j)]);
                    add_product(acc.side(s != t), e + f, u128::from(v) * u128::from(w));
                }
                if !acc.satisfies_dense_row(n) {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn high_growth_ledger_includes_both_solves_and_row_checks() {
        for (n, p) in [(55, 1), (64, 1), (128, 3), (256, 1)] {
            let a = Matrix::new(
                n,
                n,
                (0..n * n)
                    .map(|ix| {
                        let (i, j) = (ix / n, ix % n);
                        if i == j || j == n - 1 {
                            1.
                        } else if i > j {
                            -1.
                        } else {
                            0.
                        }
                    })
                    .collect(),
            )
            .unwrap();
            let x = |i, j| {
                if j == 0 {
                    1.
                } else {
                    ((i + j) % 5) as f64 - 2.
                }
            };
            let b = Matrix::new(
                n,
                p,
                (0..n * p)
                    .map(|id| (0..n).map(|k| a[(id / p, k)] * x(k, id % p)).sum())
                    .collect(),
            )
            .unwrap();
            let cap = n * n * (n + p);
            let base = fixed(n, p);
            let mut risk = false;
            let first = a.solve_inner(&b, Some(&mut risk), None).unwrap();
            assert!(risk);
            let mut meter = Meter {
                left: cap.saturating_sub(base),
            };
            let begin = meter.left;
            assert!(!checked(&a, &b, &first, &mut meter).unwrap());
            let c1 = begin - meter.left;
            meter.pay(base).unwrap();
            let piv = meter.left;
            let rk = a.solve_inner(&b, None, Some(&mut meter)).unwrap();
            let probes = piv - meter.left;
            let check = meter.left;
            let passed = checked(&a, &b, &rk, &mut meter);
            let c2 = check - meter.left;
            eprintln!(
                "LEDGER n={n} p={p} cap={cap} base_each={base} check1={c1} rook_probes={probes} check2={c2} left={} pass={passed:?}",
                meter.left
            );
            if n >= 64 {
                assert_eq!(passed, Ok(true));
                assert_eq!(a.solve_script(&b).unwrap(), rk);
            } else {
                assert!(a.solve_script(&b).is_err());
            }
        }
    }
    #[test]
    fn certifier_checks_exact_threshold_and_wide_binary_grids() {
        for n in [2usize, 8, 64, 316] {
            for s in [0, 1100, 3900] {
                for d in [-1i64, 0, 1] {
                    let mut acc = Bins::<67>::default();
                    add_product(acc.side(false), s, ((1i64 << 48) + n as i64 + d) as u128);
                    add_product(acc.side(true), s, (1u128 << 48) - n as u128);
                    assert_eq!(acc.satisfies_dense_row(n), d <= 0);
                }
            }
        }
    }
}
