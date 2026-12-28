//! Shared metered triangular LLT solve arithmetic for genuine retained factor
//! owners, both bounded and scalable. No allocation or permutation scratch.
#![allow(clippy::needless_range_loop)] // debit before indexed reads
use super::{Co, G, perm_row};
use crate::matrix::factor_native::{NormError, normalize};
use crate::runtime_foundation::host::sparse_symbolic_v1::shared_kernel::IndexWord;

#[derive(Clone, Copy)]
pub(crate) enum SolvePairs<'a, W> {
    Pairs(&'a [[W; 2]]),
    Flat(&'a [W]),
}
impl<W: Copy> SolvePairs<'_, W> {
    fn len(self) -> usize {
        match self {
            Self::Pairs(a) => a.len(),
            Self::Flat(a) => a.len() / 2,
        }
    }
    fn at(self, i: usize) -> [W; 2] {
        match self {
            Self::Pairs(a) => a[i],
            Self::Flat(a) => [a[2 * i], a[2 * i + 1]],
        }
    }
}
pub(crate) struct SolvePlan<'a, W> {
    pub p: &'a [W],
    pub lptr: &'a [W],
    pub lrows: &'a [W],
    pub incptr: &'a [W],
    pub pairs: SolvePairs<'a, W>,
    pub values: &'a [f64],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    Forward,
    Backward,
}
impl Direction {
    fn groups(self) -> (G, G, G) {
        match self {
            Self::Forward => (G::ForwardRowSetup, G::ForwardTerm, G::ForwardCell),
            Self::Backward => (G::BackwardRowSetup, G::BackwardTerm, G::BackwardCell),
        }
    }
    fn operations(self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self {
            Self::Forward => (
                "forward_product",
                "forward_add",
                "forward_subtract",
                "forward_divide",
            ),
            Self::Backward => (
                "backward_product",
                "backward_add",
                "backward_subtract",
                "backward_divide",
            ),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    RowSetup,
    ProductAttempt,
    ProductComplete,
    AddAttempt,
    AddComplete,
    TermComplete,
    SubtractAttempt,
    SubtractComplete,
    DivideAttempt,
    DivideComplete,
    Store,
    RowComplete,
}
pub(crate) trait SolveMeter {
    type Error;
    fn charge(&mut self, g: G, coords: Co) -> Result<(), Self::Error>;
    fn coords_mut(&mut self) -> &mut Co;
    fn bump(&mut self, dir: Direction, step: Step);
    fn normalization_attempt(&mut self);
    fn normalization_complete(&mut self);
    fn identity(&self) -> Self::Error;
    fn layout(&self) -> Self::Error;
    fn arithmetic(&self, op: &'static str, raw: u64) -> Self::Error;
    fn normalization_error(&self, err: NormError, original: u64) -> Self::Error;
}
fn idx<W: IndexWord, M: SolveMeter>(w: W, c: &M) -> Result<usize, M::Error> {
    if w == W::SENT {
        return Err(c.identity());
    }
    usize::try_from(w.to_u64()).map_err(|_| c.identity())
}
fn finite<M: SolveMeter>(v: f64, c: &M, op: &'static str) -> Result<f64, M::Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(c.arithmetic(op, v.to_bits()))
    }
}

/// Normalize directly into the final result buffer in original row order.
/// Caller owns admission and capacity. Refuse before push if that proof fails.
pub(crate) fn normalize_column<M: SolveMeter>(
    n: usize,
    r: usize,
    scale: f64,
    out: &mut Vec<f64>,
    mut read: impl FnMut(usize) -> Option<f64>,
    c: &mut M,
) -> Result<(), M::Error> {
    for i in 0..n {
        c.charge(
            G::NormalizeWord,
            Co {
                rhs: Some(r as u64),
                original_row: Some(i as u64),
                ..Co::default()
            },
        )?;
        let v = read(i).ok_or_else(|| c.layout())?;
        c.normalization_attempt();
        let z = normalize(v, scale).map_err(|e| c.normalization_error(e, v.to_bits()))?;
        if out.len() >= out.capacity() {
            return Err(c.identity());
        }
        out.push(z);
        c.normalization_complete();
    }
    Ok(())
}
pub(crate) fn triangular_row<W: IndexWord, M: SolveMeter>(
    plan: &SolvePlan<'_, W>,
    x: &mut [f64],
    r: usize,
    j: usize,
    dir: Direction,
    c: &mut M,
) -> Result<(), M::Error> {
    let (setup, term, cell) = dir.groups();
    let (product_op, add_op, subtract_op, divide_op) = dir.operations();
    let n = x.len();
    let mut coords = perm_row(r, j);
    c.charge(setup, coords)?;
    let old = idx(plan.p[j], c)?;
    coords.original_row = Some(old as u64);
    *c.coords_mut() = coords;
    if old >= n {
        return Err(c.identity());
    }
    let (diag, end) = (idx(plan.lptr[j], c)?, idx(plan.lptr[j + 1], c)?);
    if diag >= end || end > plan.values.len() || idx(plan.lrows[diag], c)? != j {
        return Err(c.identity());
    }
    let diagonal = plan.values[diag];
    if !diagonal.is_finite() || diagonal <= 0.0 {
        return Err(c.identity());
    }
    let (start, stop) = match dir {
        Direction::Forward => {
            let lo = idx(plan.incptr[j], c)?;
            let hi = idx(plan.incptr[j + 1], c)?;
            if lo > hi || hi > plan.pairs.len() {
                return Err(c.identity());
            }
            (lo, hi)
        }
        Direction::Backward => (diag + 1, end),
    };
    c.bump(dir, Step::RowSetup);
    let mut accum = -0.0_f64;
    let mut previous = None;
    for t in start..stop {
        c.charge(
            term,
            Co {
                term_slot: Some(t as u64),
                ..coords
            },
        )?;
        let (k, s) = match dir {
            Direction::Forward => {
                let [k, s] = plan.pairs.at(t);
                let (k, s) = (idx(k, c)?, idx(s, c)?);
                if k >= j || previous.is_some_and(|v| v >= k) {
                    return Err(c.identity());
                }
                let (a, z) = (idx(plan.lptr[k], c)?, idx(plan.lptr[k + 1], c)?);
                if s <= a || s >= z || z > plan.values.len() || idx(plan.lrows[s], c)? != j {
                    return Err(c.identity());
                }
                (k, s)
            }
            Direction::Backward => {
                let k = idx(plan.lrows[t], c)?;
                if k <= j || k >= n || previous.is_some_and(|v| v >= k) {
                    return Err(c.identity());
                }
                (k, t)
            }
        };
        previous = Some(k);
        c.coords_mut().prior_row = Some(k as u64);
        c.coords_mut().csc_slot = Some(s as u64);
        let oldk = idx(plan.p[k], c)?;
        if oldk >= n {
            return Err(c.identity());
        }
        let a = plan.values[s];
        let v = x[oldk];
        if !a.is_finite() || !v.is_finite() {
            return Err(c.identity());
        }
        c.bump(dir, Step::ProductAttempt);
        let z = finite(a * v, c, product_op)?;
        c.bump(dir, Step::ProductComplete);
        c.bump(dir, Step::AddAttempt);
        accum = finite(accum + z, c, add_op)?;
        c.bump(dir, Step::AddComplete);
        c.bump(dir, Step::TermComplete);
    }
    coords.csc_slot = Some(diag as u64);
    c.charge(cell, coords)?;
    c.bump(dir, Step::SubtractAttempt);
    let numerator = finite(x[old] - accum, c, subtract_op)?;
    c.bump(dir, Step::SubtractComplete);
    c.bump(dir, Step::DivideAttempt);
    let value = finite(numerator / diagonal, c, divide_op)?;
    c.bump(dir, Step::DivideComplete);
    x[old] = value;
    c.bump(dir, Step::Store);
    c.bump(dir, Step::RowComplete);
    Ok(())
}
