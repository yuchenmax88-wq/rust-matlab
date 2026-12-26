//! Isolated f64 linear correction on already scaled, unique Jacobian entries.
//! Not a stamp accumulator, nonlinear solver, or exact-rank certificate.
#![forbid(unsafe_code)]
#[path = "free.rs"]
pub(super) mod free;
#[path = "hyper.rs"]
pub(super) mod hyper;
#[path = "order.rs"]
mod order;
mod wide;
use std::collections::{BTreeMap, BTreeSet};
type Row = BTreeMap<usize, f64>;
pub type Entry = (usize, usize, f64);
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    pub slots: usize,
    pub work: usize,
}
impl Default for Budget {
    fn default() -> Self {
        Self {
            slots: 131072,
            work: 8_000_000,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Answer {
    pub x: Vec<f64>,
    pub peak_slots: usize,
    pub work: usize,
    pub pivots: usize,
    pub eta: f64,
    pub condition_proxy: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    Dimensions,
    Coordinate,
    Duplicate,
    Range,
    Slots,
    Work,
    RankOrScale,
    Condition,
    Residual,
}
type R<T> = Result<T, Refusal>;
// Keep all intermediate factors/results away from the representational ends.
// Two nonzero accepted values never multiply into the underflow region.
fn normal(x: f64) -> R<f64> {
    if x == 0.0 || (2f64.powi(-250)..=2f64.powi(250)).contains(&x.abs()) {
        Ok(x)
    } else {
        Err(Refusal::Range)
    }
}
fn tick(work: &mut usize, lim: usize) -> R<()> {
    charge(work, lim, 1)
}
// Virtual visits keep the exact legacy Work boundary without looking up zeros.
fn charge(work: &mut usize, lim: usize, amount: usize) -> R<()> {
    *work = work.checked_add(amount).ok_or(Refusal::Work)?;
    if *work > lim {
        Err(Refusal::Work)
    } else {
        Ok(())
    }
}
#[derive(Default)]
pub(super) struct Ordering {
    pub(super) stage: Stage,
    pub(super) work: usize,
    pub(super) bandwidth_in: usize,
    pub(super) bandwidth_used: usize,
}
#[derive(Default, Copy, Clone, PartialEq)]
pub(super) enum Stage {
    #[default]
    NotReached,
    Ineligible,
    Checking,
    Asymmetric,
    NoGain,
    Applied,
}
impl Stage {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::NotReached => "not_reached",
            Self::Ineligible => "ineligible",
            Self::Checking => "incomplete",
            Self::Asymmetric => "asymmetric",
            Self::NoGain => "no_gain",
            Self::Applied => "applied",
        }
    }
}
// The public callers choose once; neither strategy ever retries the other.
// Natural allocates no active index, never computes or charges a proposal.
enum Strategy<'a> {
    Natural,
    Ordered(&'a mut Ordering),
    Free(&'a mut free::Report),
    Hyper(&'a mut hyper::Report),
}
/// slots counts factor entries including retained L (input entries are borrowed
/// separately); work counts input/reordering, pivot scans, row visits, updates,
/// the backward sweep, original-coordinate recovery and residual terms.
/// Limits clamp to fixed hard maxima; not a cap on allocator bytes or CPU cycles.
pub fn solve(n: usize, entries: &[Entry], b: &[f64], budget: Budget) -> R<Answer> {
    solve_with(n, entries, b, budget, Strategy::Natural, None)
}
pub(super) fn solve_ordered(
    n: usize,
    entries: &[Entry],
    b: &[f64],
    budget: Budget,
    ord: &mut Ordering,
) -> R<Answer> {
    solve_with(n, entries, b, budget, Strategy::Ordered(ord), None)
}
pub(super) fn solve_free(
    n: usize,
    a: &[Entry],
    rhs: &[f64],
    budget: Budget,
    report: &mut free::Report,
) -> R<free::FreeAnswer> {
    let numeric = solve_with(n, a, rhs, budget, Strategy::Free(report), None)?;
    let required = Budget {
        slots: numeric.peak_slots.max(report.graph_peak),
        work: numeric.work,
    };
    Ok(free::FreeAnswer { numeric, required })
}
pub(super) fn solve_hyper(
    n: usize,
    a: &[Entry],
    rhs: &[f64],
    budget: Budget,
    report: &mut hyper::Report,
) -> R<free::FreeAnswer> {
    let numeric = solve_with(n, a, rhs, budget, Strategy::Hyper(report), None)?;
    let required = Budget {
        slots: numeric.peak_slots.max(report.graph_peak),
        work: numeric.work,
    };
    Ok(free::FreeAnswer { numeric, required })
}
#[derive(Default)]
pub struct Retained {
    pub row_old: Vec<usize>,
    pub col_new: Vec<usize>,
    pub factors: Vec<Row>,
}
pub fn retained(
    n: usize,
    entries: &[Entry],
    b: &[f64],
    budget: Budget,
    store: &mut Retained,
) -> R<Answer> {
    solve_with(n, entries, b, budget, Strategy::Natural, Some(store))
}
fn solve_with(
    n: usize,
    entries: &[Entry],
    b: &[f64],
    budget: Budget,
    strategy: Strategy<'_>,
    mut store: Option<&mut Retained>,
) -> R<Answer> {
    let indexed = !matches!(strategy, Strategy::Natural);
    if n == 0 || n > 4096 || b.len() != n {
        return Err(Refusal::Dimensions);
    }
    let slots = budget.slots.min(Budget::default().slots);
    let limit = budget.work.min(Budget::default().work);
    if entries.len() > slots {
        return Err(Refusal::Slots);
    }
    let mut work = 0;
    let mut row_nnz = vec![0usize; n];
    let mut singleton_col = vec![None; n];
    let mut scale = vec![0f64; n];
    let mut old_bw = 0usize;
    let mut largest = 0f64;
    let mut wide = false;
    let mut anchor = vec![false; n];
    for &(i, j, v) in entries {
        tick(&mut work, limit)?;
        if i >= n || j >= n || v == 0. {
            return Err(Refusal::Coordinate);
        }
        if normal(v).is_ok() {
            anchor[i] = true;
        } else {
            wide::machine(v)?;
            wide = true;
        }
        if indexed {
            old_bw = old_bw.max(i.abs_diff(j));
        }
        row_nnz[i] += 1;
        // Only powers of two: pinned RHS division is exact in the admitted
        // envelope. Never infer a structural zero from a small coefficient.
        singleton_col[i] = ((v.to_bits() & ((1u64 << 52) - 1)) == 0).then_some(j);
        scale[i] = wide::machine(scale[i] + v.abs())?;
        largest = largest.max(v.abs());
    }
    let mode = wide::Mode(wide);
    if wide {
        for a in anchor {
            tick(&mut work, limit)?;
            if !a {
                return Err(Refusal::Range);
            }
        }
    }
    let norm = scale.into_iter().fold(0f64, f64::max);
    // P A Q = [D 0; C B], with D diagonal. A singleton pivot has no
    // trailing row entries, so even a larger entry in C cannot cause
    // coefficient growth or fill in B. Keep its multiplier in L for the
    // unchanged full-system condition majorant; never discard a row.
    let mut rmap = vec![usize::MAX; n];
    let mut cmap = vec![usize::MAX; n];
    let mut widest = 0;
    let mut fixed = 0;
    for i in 0..n {
        tick(&mut work, limit)?;
        if matches!(&strategy, Strategy::Hyper(_)) {
            widest = widest.max(row_nnz[i]);
        }
        if row_nnz[i] == 1
            && let Some(j) = singleton_col[i]
            && cmap[j] == usize::MAX
        {
            rmap[i] = fixed;
            cmap[j] = fixed;
            fixed += 1;
        }
    }
    for map in [&mut rmap, &mut cmap] {
        let mut next = fixed;
        for idx in map {
            tick(&mut work, limit)?;
            if *idx == usize::MAX {
                *idx = next;
                next += 1;
            }
        }
    }
    match strategy {
        Strategy::Natural => (),
        Strategy::Ordered(ord) => ord.consider(
            entries,
            fixed,
            old_bw,
            (&mut rmap, &mut cmap),
            &mut work,
            limit,
        )?,
        Strategy::Hyper(report) => hyper::apply(
            entries,
            fixed,
            (&mut rmap, &mut cmap),
            widest,
            &mut work,
            Budget { slots, work: limit },
            report,
        )?,
        Strategy::Free(report) => free::apply(
            entries,
            fixed,
            (&mut rmap, &mut cmap),
            &mut work,
            Budget { slots, work: limit },
            report,
        )?,
    }
    if let Some(t) = store.as_mut() {
        t.row_old = vec![0; n];
        for (i, j) in rmap.iter().enumerate() {
            tick(&mut work, limit)?;
            t.row_old[*j] = i;
        }
    }
    let mut rhs = vec![0.; n];
    for (i, &v) in b.iter().enumerate() {
        tick(&mut work, limit)?;
        rhs[rmap[i]] = normal(v)?;
    }
    let mut rows = vec![Row::new(); n];
    // Strictly active (non-eliminated) current row positions, not physical IDs.
    // At most one auxiliary membership per live numerical entry.
    let mut cols = indexed.then(|| vec![BTreeSet::<usize>::new(); n]);
    for &(i, j, v) in entries {
        tick(&mut work, limit)?;
        if rows[rmap[i]].insert(cmap[j], v).is_some() {
            return Err(Refusal::Duplicate);
        }
        if let Some(idx) = &mut cols {
            idx[cmap[j]].insert(rmap[i]);
        }
    }
    let mut limage = vec![1.; n]; // bound forward-substitution row sum on PA=LU
    let mut peak = entries.len();
    let mut used = peak;
    let mut pivots = 0;
    for k in 0..n {
        let mut pick = k;
        let mut best = 0.;
        // Keep structural singleton pivots. Use ordinary partial pivoting
        // on the remaining unrestricted block. All pivot gates still apply.
        let stop = if k < fixed { k + 1 } else { n };
        let mut active = cols.as_mut().map(|idx| std::mem::take(&mut idx[k]));
        charge(&mut work, limit, stop - k)?;
        // Scanning the full range or the ascending structural subset yields
        // the same tie-break. The gate is checked only after that entire scan.
        let natural_end = if indexed { k } else { stop };
        let column_ids = active.iter().flat_map(|a| a.range(k..stop).copied());
        for i in (k..natural_end).chain(column_ids) {
            let val = rows[i].get(&k).copied().unwrap_or(0.).abs();
            if val > best {
                best = val;
                pick = i
            }
        }
        if best <= largest * (64. * f64::EPSILON * n as f64) {
            return Err(Refusal::RankOrScale);
        }
        // Remove the pivot from all future columns before moving row k.
        if let (Some(cols), Some(active)) = (&mut cols, &mut active) {
            for &j in rows[pick].range(k + 1..).map(|(j, _)| j) {
                cols[j].remove(&pick);
            }
            if pick != k {
                for &j in rows[k].range(k + 1..).map(|(j, _)| j) {
                    cols[j].remove(&k);
                    cols[j].insert(pick);
                }
                if !active.contains(&k) {
                    active.remove(&pick);
                }
            }
            active.remove(&k);
        }
        if pick != k {
            if let Some(t) = store.as_mut() {
                tick(&mut work, limit)?;
                t.row_old.swap(pick, k);
            }
            rows.swap(pick, k);
            rhs.swap(pick, k);
            limage.swap(pick, k);
            pivots += 1
        }
        let (front, rest) = rows.split_at_mut(k + 1);
        let prow = &front[k];
        let pivot = prow[&k];
        let mut scan = k + 1;
        let natural_end = if indexed { scan } else { n };
        for i in (scan..natural_end).chain(active.into_iter().flatten()) {
            // Preserve visit/operation interleaving for budget/refusal precedence.
            charge(&mut work, limit, i + 1 - scan)?;
            scan = i + 1;
            let row = &mut rest[i - k - 1];
            let Some(&ak) = row.get(&k) else { continue };
            let m = mode.div(ak, pivot)?;
            // Store multiplier where the original coefficient already lived.
            row.insert(k, m);
            rhs[i] = mode.fma(-m, rhs[k], rhs[i])?;
            limage[i] = mode.fma(m.abs(), limage[k], limage[i])?;
            for (&j, &p) in prow.range(k + 1..) {
                tick(&mut work, limit)?;
                let old = row.get(&j).copied();
                let next = mode.fma(-m, p, old.unwrap_or(0.))?;
                if next == 0. {
                    if old.is_some() {
                        row.remove(&j);
                        if let Some(idx) = &mut cols {
                            idx[j].remove(&i);
                        }
                        used -= 1;
                    }
                } else {
                    if old.is_none() {
                        if used >= slots {
                            return Err(Refusal::Slots);
                        }
                        used += 1;
                        if let Some(idx) = &mut cols {
                            idx[j].insert(i);
                        }
                        peak = peak.max(used);
                    }
                    row.insert(j, next);
                }
            }
        }
        charge(&mut work, limit, n - scan)?;
    }
    let mut x = vec![0.; n];
    let mut inv = vec![0.; n];
    for k in (0..n).rev() {
        let mut s = rhs[k];
        let mut h = limage[k];
        for (&j, &p) in rows[k].range(k + 1..) {
            tick(&mut work, limit)?;
            s = mode.fma(-p, x[j], s)?;
            h = mode.fma(p.abs(), inv[j], h)?;
        }
        x[k] = mode.div(s, rows[k][&k])?;
        inv[k] = mode.div(h, rows[k][&k].abs())?;
    }
    // Majorant based on the floating factors (may overestimate dramatically);
    // not a proof for the exact A or an accurate condition-number estimator.
    let cond = normal(mode.fma(norm, inv.into_iter().fold(0f64, f64::max), 0.)?)?;
    if cond > 1.0e10 {
        return Err(Refusal::Condition);
    }
    let x: Vec<_> = cmap
        .iter()
        .map(|&j| {
            tick(&mut work, limit)?;
            Ok(x[j])
        })
        .collect::<R<_>>()?;
    let mut residual: Vec<_> = b.iter().map(|v| -v).collect();
    let mut denom: Vec<_> = b.iter().map(|v| v.abs()).collect();
    for &(i, j, v) in entries {
        tick(&mut work, limit)?;
        residual[i] = mode.fma(v, x[j], residual[i])?;
        denom[i] = mode.fma(v.abs(), x[j].abs(), denom[i])?;
    }
    let eta = residual
        .iter()
        .zip(&denom)
        .map(|(a, &d)| {
            if d == 0. {
                if *a == 0. { 0. } else { f64::INFINITY }
            } else {
                a.abs() / d
            }
        })
        .fold(0f64, f64::max);
    if eta > 1e-12 {
        return Err(Refusal::Residual);
    }
    if wide {
        wide::certify(entries, b, &x, &mut work, limit)?;
    }
    if let Some(t) = store {
        tick(&mut work, limit)?;
        t.col_new = cmap;
        t.factors = rows;
    }
    Ok(Answer {
        x,
        peak_slots: peak,
        work,
        pivots,
        eta,
        condition_proxy: cond,
    })
}

#[cfg(test)]
mod shared_kernel_tests {
    use super::*;
    #[test]
    fn both_traversals_preserve_pivot_ties_cancellations_and_natural_work_bound() {
        let a = [
            (0, 1, 3.),
            (0, 2, 3.),
            (1, 0, 2.),
            (1, 1, -1.),
            (1, 3, 1.),
            (2, 0, -2.),
            (2, 1, 1.),
            (2, 2, 1.),
            (3, 2, 2.),
            (3, 3, 3.),
        ];
        let rhs = [15., 4., 3., 18.];
        for indexed in [false, true] {
            let run = |slots, work| {
                let budget = Budget { slots, work };
                if indexed {
                    solve_ordered(4, &a, &rhs, budget, &mut Ordering::default())
                } else {
                    solve(4, &a, &rhs, budget)
                }
            };
            let ans = run(10, 73).unwrap();
            assert_eq!(ans.x, [1., 2., 3., 4.]);
            assert_eq!((ans.pivots, ans.peak_slots, ans.work), (2, 10, 73));
            assert_eq!(
                (ans.eta.to_bits(), ans.condition_proxy.to_bits()),
                (0, 50f64.to_bits())
            );
            assert_eq!(run(10, 72).unwrap_err(), Refusal::Work);
            assert_eq!(run(9, 73).unwrap_err(), Refusal::Slots);
        }
    }
}

#[cfg(test)]
#[test]
fn free_ordering_preserves_pinned_solution_and_charges_symbolic_work() {
    let n = 70;
    let mut a = vec![(0, 0, 1.)];
    let mut rhs = vec![3.; n];
    for (i, b) in rhs.iter_mut().enumerate().skip(1) {
        a.push((i, 0, -0.25));
        a.push((i, i, 4.0));
        a.push((i, 1 + i % (n - 1), -0.5));
        *b = 3. * (4. - 0.25 - 0.5);
    }
    let mut r = free::Report::default();
    let v = solve_free(n, &a, &rhs, Budget::default(), &mut r).unwrap();
    assert!(v.numeric.x.iter().all(|y| (*y - 3.).abs() < 1e-12));
    assert_eq!(v.required.slots, v.numeric.peak_slots.max(r.graph_peak));
    assert!(r.applied && r.fixed == 1 && r.free == n - 1 && r.work > 0 && r.graph_peak > 0);
    assert_eq!(
        solve_free(
            n,
            &a,
            &rhs,
            Budget {
                slots: Budget::default().slots,
                work: v.required.work - 1
            },
            &mut free::Report::default()
        )
        .unwrap_err(),
        Refusal::Work
    );
}
