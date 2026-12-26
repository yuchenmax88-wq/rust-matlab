//! Real compressed sparse rows. API indices are zero-based, unlike script triplets.
use crate::{
    Matrix, Result,
    limits::{LINEAR_WORK, MATRIX_ELEMENTS, SPARSE_ENTRIES},
};
#[derive(Clone, Debug)]
pub struct CsrMatrix {
    cols: usize,
    row: Vec<usize>,
    col: Vec<usize>,
    values: Vec<f64>,
}
#[derive(Debug)]
pub struct CgResult {
    pub solution: Matrix,
    pub iterations: usize,
    pub relative_residual: f64,
}
// Internal convergence policy used only by the script's existing second
// (Jacobi-equilibrated) attempt. A hard error is distinct from an original
// componentwise-row refusal, which may consume one more charged iteration.
enum CgAcceptance {
    Accept,
    Retry(String),
}
type CgCandidateCheck<'a> = dyn FnMut(&Matrix) -> Result<CgAcceptance> + 'a;

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
fn largest(x: &[f64]) -> f64 {
    x.iter().copied().map(f64::abs).fold(0., f64::max)
}
impl CsrMatrix {
    pub fn from_triplets(
        rows: usize,
        cols: usize,
        entries: &[(usize, usize, f64)],
    ) -> Result<Self> {
        if rows.min(cols) == 0 || rows.max(cols) > MATRIX_ELEMENTS || entries.len() > SPARSE_ENTRIES
        {
            return Err("sparse shape or entry limit".into());
        }
        let mut t = entries.to_vec();
        if t.iter()
            .any(|&(r, c, v)| r >= rows || c >= cols || !v.is_finite())
        {
            return Err("invalid sparse triplet".into());
        }
        t.sort_by_key(|&(r, c, _)| (r, c));
        let mut a = Self {
            cols,
            row: vec![0; rows + 1],
            col: vec![],
            values: vec![],
        };
        for group in t.chunk_by(|a, b| a.0 == b.0 && a.1 == b.1) {
            let (r, c, _) = group[0];
            let value = group.iter().map(|e| e.2).sum::<f64>();
            if !value.is_finite() {
                return Err("sparse entry overflow".into());
            }
            if value != 0. {
                a.row[r + 1] += 1;
                a.col.push(c);
                a.values.push(value)
            }
        }
        for r in 0..rows {
            a.row[r + 1] += a.row[r]
        }
        a.col.shrink_to_fit();
        a.values.shrink_to_fit();
        Ok(a)
    }
    // Research adapter exposes canonical coordinates without a dense copy.
    #[cfg(any(test, feature = "runtime-foundation-experimental"))]
    pub(crate) fn entries_for_value(&self) -> impl Iterator<Item = (usize, usize, f64)> + '_ {
        (0..self.dims().0)
            .flat_map(move |i| self.range(i).map(move |k| (i, self.col[k], self.values[k])))
    }
    pub fn dims(&self) -> (usize, usize) {
        (self.row.len() - 1, self.cols)
    }
    pub fn nnz(&self) -> usize {
        self.values.len()
    }
    /// Buffer capacities, excluding the struct and allocator bookkeeping.
    pub fn storage_bytes(&self) -> usize {
        (self.row.capacity() + self.col.capacity()) * size_of::<usize>()
            + self.values.capacity() * size_of::<f64>()
    }
    fn range(&self, i: usize) -> std::ops::Range<usize> {
        self.row[i]..self.row[i + 1]
    }
    pub fn transpose(&self) -> Self {
        let mut row = vec![0; self.cols + 1];
        for &j in &self.col {
            row[j + 1] += 1
        }
        for j in 0..self.cols {
            row[j + 1] += row[j]
        }
        let mut next = row.clone();
        let mut out = Self {
            cols: self.dims().0,
            row,
            col: vec![0; self.nnz()],
            values: vec![0.; self.nnz()],
        };
        for i in 0..self.dims().0 {
            for k in self.range(i) {
                let j = self.col[k];
                out.col[next[j]] = i;
                out.values[next[j]] = self.values[k];
                next[j] += 1;
            }
        }
        out
    }
    pub fn to_dense(&self) -> Result<Matrix> {
        let mut m = Matrix::fill(self.dims().0, self.cols, 0.)?;
        for i in 0..self.dims().0 {
            for k in self.range(i) {
                m[(i, self.col[k])] = self.values[k]
            }
        }
        Ok(m)
    }
    pub fn product(&self, b: &Matrix) -> Result<Matrix> {
        let (n, p) = b.dims();
        if n != self.cols || self.nnz() > LINEAR_WORK / p {
            return Err("sparse product shape or work limit".into());
        }
        let mut out = Matrix::fill(self.dims().0, p, 0.)?;
        for i in 0..self.dims().0 {
            for k in self.range(i) {
                for j in 0..p {
                    out[(i, j)] += self.values[k] * b[(self.col[k], j)]
                }
            }
        }
        if out.values().iter().any(|v| !v.is_finite()) {
            return Err("sparse product overflow".into());
        }
        Ok(out)
    }
    fn multiply(&self, x: &[f64], out: &mut [f64]) {
        for (i, y) in out.iter_mut().enumerate() {
            *y = self.range(i).map(|k| self.values[k] * x[self.col[k]]).sum()
        }
    }
    /// Script-facing symmetric Jacobi equilibration followed by a row-wise
    /// check of the original system. This is a backward-error screening,
    /// not a condition-number or forward-error certificate.
    pub(crate) fn solve_script_cg(&self, b: &Matrix, rtol: f64) -> Result<Matrix> {
        let (m, n) = self.dims();
        if m != n || b.dims() != (n, 1) {
            return Err("CG shape mismatch".into());
        }
        // Keep the existing unscaled SPD result when it meets the extra
        // contract; only retry under equilibration when it does not.
        // The bound conservatively includes the original-row checks and both
        // attempts, not just the matrix-vector iteration.
        let budget = LINEAR_WORK / (4 * self.nnz() + 12 * n);
        let first_cap = n.min(budget);
        let first = self.solve_cg(b, rtol, first_cap);
        let (used, first_error) = match first {
            Ok(cg) => match self.check_script_rows(b.values(), cg.solution.values(), rtol) {
                Ok(()) => return Ok(cg.solution),
                Err(e) => (cg.iterations.max(1), e),
            },
            Err(e) => (first_cap, e),
        };
        let max_iter = n.min(budget.saturating_sub(used));
        if max_iter == 0 {
            return Err(first_error);
        }
        let mut d = Vec::with_capacity(n);
        for i in 0..n {
            let diag = self
                .range(i)
                .find_map(|k| (self.col[k] == i).then_some(self.values[k]))
                .filter(|&v| v > 0.0)
                .ok_or("CG requires positive diagonal")?;
            d.push(diag.sqrt());
        }
        let mut scaled = self.clone();
        for i in 0..n {
            for k in self.range(i) {
                let j = self.col[k];
                // Canonical ordering preserves exact symmetry of matching
                // stored entries. Nonrepresentable nonzero scaling refuses.
                let (a, z) = (d[i].min(d[j]), d[i].max(d[j]));
                let value = self.values[k] / a / z;
                if !value.is_finite() || value == 0.0 {
                    return Err("CG matrix equilibration out of range".into());
                }
                scaled.values[k] = value;
            }
        }
        let scale_vector = |values: &[f64]| -> Result<Matrix> {
            Matrix::new(
                n,
                1,
                values
                    .iter()
                    .zip(&d)
                    .map(|(&v, &di)| {
                        let z = v / di;
                        if !z.is_finite() || (v != 0.0 && z == 0.0) {
                            Err("CG vector equilibration out of range".into())
                        } else {
                            Ok(z)
                        }
                    })
                    .collect::<Result<Vec<_>>>()?,
            )
        };
        // Check original symmetry, not only potentially rounded scaled values.
        let at = self.transpose();
        if at.row != self.row || at.col != self.col || at.values != self.values {
            return Err("CG requires symmetry".into());
        }
        let rhs = scale_vector(b.values())?;
        // Preserve the old first attempt and the first valid result of the
        // old second attempt. Only an original-row refusal after the scaled
        // true-norm check may continue that SAME normalized recurrence. Each
        // eligible candidate consumes its own iteration's existing outer
        // 4*nnz+12*n abstract charge (including the two original row scans).
        // Carry the accepted original Matrix out of the callback: do not map
        // or verify it again without a charge.
        let mut accepted = None;
        let mut check = |candidate: &Matrix| {
            let x = scale_vector(candidate.values())?;
            match self.check_script_rows(b.values(), x.values(), rtol) {
                Ok(()) => {
                    accepted = Some(x);
                    Ok(CgAcceptance::Accept)
                }
                Err(e) => Ok(CgAcceptance::Retry(e)),
            }
        };
        scaled.solve_cg_inner(&rhs, rtol, max_iter, Some(&mut check))?;
        accepted.ok_or_else(|| "CG guarded candidate not accepted".into())
    }

    fn check_script_rows(&self, b: &[f64], x: &[f64], rtol: f64) -> Result<()> {
        // Binary decomposition is exact for finite nonzero f64, including
        // subnormals. Multiplying mantissas avoids losing all information
        // about a small original row (or overflowing a large product).
        fn parts(v: f64) -> Option<(f64, i32)> {
            if v == 0.0 {
                return None;
            }
            let bits = v.to_bits();
            let exponent = ((bits >> 52) & 0x7ff) as i32;
            if exponent == 0 {
                return parts(v * (1u64 << 54) as f64).map(|(m, e)| (m, e - 54));
            }
            let m = f64::from_bits((bits & 0x800f_ffff_ffff_ffff) | (1023u64 << 52));
            Some((m, exponent - 1023))
        }
        fn scaled(term: Option<(f64, i32)>, ceiling: i32) -> f64 {
            match term {
                Some((m, e)) if e - ceiling >= -1022 => {
                    let power = f64::from_bits(((e - ceiling + 1023) as u64) << 52);
                    m * power
                }
                // Every omitted normalized term is below 4*2^-1023;
                // with this bounded sparse shape it is immaterial at the
                // script's fixed tolerance, not evidence that it was zero.
                _ => 0.0,
            }
        }
        for (i, &rhs) in b.iter().enumerate() {
            let product = |k: usize| {
                let (a, ae) = parts(self.values[k])?;
                let (v, ve) = parts(x[self.col[k]])?;
                Some((a * v, ae + ve))
            };
            let rhs = parts(rhs);
            let mut ceiling = rhs.map(|(_, e)| e);
            for k in self.range(i) {
                if let Some((_, e)) = product(k) {
                    ceiling = Some(ceiling.map_or(e, |old| old.max(e)));
                }
            }
            let Some(ceiling) = ceiling else {
                continue;
            };
            let mut sum = -scaled(rhs, ceiling);
            let mut magnitude = sum.abs();
            let mut tail = 0.0;
            for k in self.range(i) {
                let term = scaled(product(k), ceiling);
                magnitude += term.abs();
                let next = sum + term;
                let low = if sum.abs() >= term.abs() {
                    (sum - next) + term
                } else {
                    (term - next) + sum
                };
                tail += low;
                sum = next;
            }
            let error = (sum + tail).abs() / magnitude;
            if !error.is_finite() || error > rtol {
                return Err(format!(
                    "CG original row {} backward error exceeds tolerance",
                    i + 1
                ));
            }
        }
        Ok(())
    }

    /// Conjugate gradient for symmetric positive definite matrices and a single RHS.
    /// Positive curvature is checked on visited directions. This does not certify SPD.
    pub fn solve_cg(&self, b: &Matrix, rtol: f64, max_iter: usize) -> Result<CgResult> {
        self.solve_cg_inner(b, rtol, max_iter, None)
    }

    fn solve_cg_inner(
        &self,
        b: &Matrix,
        rtol: f64,
        max_iter: usize,
        mut check: Option<&mut CgCandidateCheck<'_>>,
    ) -> Result<CgResult> {
        let (m, n) = self.dims();
        if m != n
            || b.dims() != (n, 1)
            || !(0. < rtol && rtol < 1.)
            || max_iter == 0
            || max_iter > LINEAR_WORK / (self.nnz() + 6 * n)
        {
            return Err("CG shape, tolerance or work limit".into());
        }
        let mut a = self.transpose();
        if a.row != self.row || a.col != self.col || a.values != self.values {
            return Err("CG requires symmetry".into());
        }
        for i in 0..n {
            if !self
                .range(i)
                .any(|k| self.col[k] == i && self.values[k] > 0.)
            {
                return Err("CG requires positive diagonal".into());
            }
        }
        let mut x = vec![0.; n];
        let bs = largest(b.values());
        if bs == 0. {
            // A script zero RHS was already accepted in its unchanged first
            // attempt; equilibration refuses nonzero underflow. No unmetered
            // callback at iteration zero.
            if check.is_some() {
                return Err("CG guarded zero RHS".into());
            }
            return Ok(CgResult {
                solution: Matrix::new(n, 1, x)?,
                iterations: 0,
                relative_residual: 0.,
            });
        }
        let scale = largest(&a.values);
        for v in &mut a.values {
            *v /= scale
        }
        let mut r = b.values().iter().map(|&x| x / bs).collect::<Vec<_>>();
        let mut p = r.clone();
        let mut ap = vec![0.; n];
        let initial = dot(&r, &r);
        let mut rr = initial;
        let mut first_row_error = None;
        for iteration in 1..=max_iter {
            a.multiply(&p, &mut ap);
            let pap = dot(&p, &ap);
            if !pap.is_finite() || pap <= 0. {
                return Err("CG lost positive curvature".into());
            }
            let alpha = rr / pap;
            for i in 0..n {
                x[i] += alpha * p[i];
                r[i] -= alpha * ap[i]
            }
            let next = dot(&r, &r);
            if !next.is_finite() {
                return Err("CG residual overflow".into());
            }
            if next.sqrt() <= rtol * initial.sqrt() {
                let candidate = if check.is_some() {
                    // One map pass, not clone then scale. Retain normalized
                    // x only while evaluating the guarded candidate; it is
                    // required to continue the same recurrence on row refusal.
                    x.iter().map(|&v| v * (bs / scale)).collect()
                } else {
                    // Preserve the public/native solver's in-place conversion.
                    for v in &mut x {
                        *v *= bs / scale
                    }
                    std::mem::take(&mut x)
                };
                let solution = Matrix::new(n, 1, candidate)?;
                // Recompute against the original data before reporting convergence.
                self.multiply(solution.values(), &mut ap);
                let rel = ap
                    .iter()
                    .zip(b.values())
                    .fold(0f64, |norm, (v, y)| norm.hypot((v - y) / bs))
                    / initial.sqrt();
                if !rel.is_finite() || rel > rtol {
                    return Err("CG true residual exceeds tolerance".into());
                }
                match check.as_deref_mut() {
                    None => {
                        return Ok(CgResult {
                            solution,
                            iterations: iteration,
                            relative_residual: rel,
                        });
                    }
                    Some(accept) => match accept(&solution)? {
                        CgAcceptance::Accept => {
                            return Ok(CgResult {
                                solution,
                                iterations: iteration,
                                relative_residual: rel,
                            });
                        }
                        CgAcceptance::Retry(error) => {
                            if first_row_error.is_none() {
                                first_row_error = Some(error);
                            }
                            if next == 0. || iteration == max_iter {
                                return Err(first_row_error.expect("recorded row refusal"));
                            }
                        }
                    },
                }
            }
            for i in 0..n {
                p[i] = r[i] + (next / rr) * p[i]
            }
            rr = next;
        }
        Err(first_row_error.unwrap_or_else(|| "CG did not converge within iteration limit".into()))
    }
}

#[cfg(test)]
mod continuation_tests {
    use super::*;

    /// Fixed independent C57 CG2000 integer SPD case, with exact diagonal4
    /// Jacobi equilibration. The original norm first qualifies at step17
    /// but the original row guard rejects; the same recurrence at step18
    /// qualifies without a restart or new allowance.
    #[test]
    fn script_second_attempt_original_rows_uses_charged_next_iteration() {
        let n = 2000;
        let truth: Vec<f64> = (1..=n).map(|i| (1 + (17 * i + 3) % 23) as f64).collect();
        let mut entries = Vec::new();
        for i in 0..n {
            if i > 0 {
                entries.push((i, i - 1, -1.));
            }
            entries.push((i, i, 4.));
            if i + 1 < n {
                entries.push((i, i + 1, -1.));
            }
        }
        let a = CsrMatrix::from_triplets(n, n, &entries).unwrap();
        let mut b = vec![0.; n];
        a.multiply(&truth, &mut b);
        let rhs = Matrix::new(n, 1, b.clone()).unwrap();
        let first = a
            .solve_cg(&rhs, 1e-10, n.min(LINEAR_WORK / (4 * a.nnz() + 12 * n)))
            .unwrap();
        assert_eq!(first.iterations, 17);
        assert!(
            a.check_script_rows(&b, first.solution.values(), 1e-10)
                .unwrap_err()
                .contains("row 7 ")
        );
        let scaled_entries: Vec<_> = entries.iter().map(|&(i, j, z)| (i, j, z / 4.)).collect();
        let scaled = CsrMatrix::from_triplets(n, n, &scaled_entries).unwrap();
        let scaled_rhs = Matrix::new(n, 1, b.iter().map(|v| v / 2.).collect()).unwrap();
        for cap in [17, 18] {
            let mut checks = 0;
            let mut accepted = None;
            let mut verify = |candidate: &Matrix| {
                checks += 1;
                let mapped =
                    Matrix::new(n, 1, candidate.values().iter().map(|v| v / 2.).collect())?;
                match a.check_script_rows(&b, mapped.values(), 1e-10) {
                    Ok(()) => {
                        accepted = Some(mapped);
                        Ok(CgAcceptance::Accept)
                    }
                    Err(e) => Ok(CgAcceptance::Retry(e)),
                }
            };
            let r = scaled.solve_cg_inner(&scaled_rhs, 1e-10, cap, Some(&mut verify));
            if cap == 17 {
                assert_eq!(checks, 1);
                assert!(r.unwrap_err().contains("row 7 "));
                assert!(accepted.is_none());
            } else {
                assert_eq!(checks, 2);
                assert_eq!(r.unwrap().iterations, 18);
                let x = accepted.unwrap();
                let actual = a.solve_script_cg(&rhs, 1e-10).unwrap();
                assert_eq!(x, actual);
                assert!(
                    x.values()
                        .iter()
                        .zip(&truth)
                        .all(|(v, t)| (v - t).abs() <= 3e-9 * (1. + t.abs()))
                );
            }
        }
    }
}
