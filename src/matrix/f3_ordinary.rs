//! Private standalone ordinary IEEE F64 V1, not existing public Matrix semantics.
//! Input/output little-endian contiguous column-major bytes, no packing or fallback.
//! For each dot of k terms: |computed-exact| <= 4*k*u*sum(abs(a*b))+4*k*eta,
//! u=2^-53, eta=2^-1075. Separate binary64 mul/add, gradual underflow,
//! finite intermediates; not a certificate of relative digits or exact range.
use super::{LIMIT, WORK};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Profile {
    OrdinaryF64V1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reject {
    Shape,
    Size,
    Work,
    Length,
    #[cfg(test)]
    Layout,
    NonFiniteInput,
    NonFiniteOutput,
    Allocation,
    OutputCapacity,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Plan {
    profile: Profile,
    m: usize,
    k: usize,
    n: usize,
    work: usize,
    output_bytes: usize,
    borrowed_input_bytes: usize,
}
#[cfg(test)]
#[derive(Clone, Copy)]
struct View<'a> {
    rows: usize,
    cols: usize,
    strides: [usize; 2],
    bytes: &'a [u8],
}
#[cfg(test)]
struct Receipt {
    plan: Plan,
    output: Vec<u8>,
    scratch_heap_bytes: usize,
    copied_input_bytes: usize,
    // Coefficient numerators, exponents fixed by profile, no float bound overflow.
    scale_multiplier_2pow_minus53: usize,
    additive_multiplier_2pow_minus1075: usize,
}
#[cfg(test)]
fn read(bytes: &[u8], i: usize) -> f64 {
    f64::from_le_bytes(bytes[i * 8..i * 8 + 8].try_into().unwrap())
}
#[cfg(test)]
impl View<'_> {
    fn check(self, rows: usize, cols: usize) -> Result<(), Reject> {
        if (self.rows, self.cols) != (rows, cols) {
            return Err(Reject::Shape);
        }
        if self.strides != [1, rows] {
            return Err(Reject::Layout);
        }
        if self.bytes.len() != rows * cols * 8 {
            return Err(Reject::Length);
        }
        if self
            .bytes
            .as_chunks::<8>()
            .0
            .iter()
            .any(|x| !f64::from_le_bytes(*x).is_finite())
        {
            return Err(Reject::NonFiniteInput);
        }
        Ok(())
    }
}
const TI: usize = 16;
const TJ: usize = 32;
const TK: usize = 32;
impl Plan {
    fn new(
        profile: Profile,
        a: (usize, usize),
        b: (usize, usize),
        budget: usize,
    ) -> Result<Self, Reject> {
        let (m, k) = a;
        let (p, n) = b;
        if k != p || m == 0 || k == 0 || n == 0 {
            return Err(Reject::Shape);
        }
        let count =
            |r: usize, c: usize| r.checked_mul(c).filter(|x| *x <= LIMIT).ok_or(Reject::Size);
        let ac = count(m, k)?;
        let bc = count(k, n)?;
        let cc = count(m, n)?;
        let work = cc
            .checked_mul(k)
            .and_then(|x| x.checked_mul(2))
            .and_then(|x| x.checked_add(ac))
            .and_then(|x| x.checked_add(bc))
            .and_then(|x| x.checked_add(cc))
            .filter(|x| *x <= budget && *x <= WORK)
            .ok_or(Reject::Work)?;
        let output_bytes = cc.checked_mul(8).ok_or(Reject::Size)?;
        let borrowed_input_bytes = ac
            .checked_add(bc)
            .and_then(|x| x.checked_mul(8))
            .ok_or(Reject::Size)?;
        Ok(Self {
            profile,
            m,
            k,
            n,
            work,
            output_bytes,
            borrowed_input_bytes,
        })
    }
    #[cfg(test)]
    fn execute(self, a: View<'_>, b: View<'_>) -> Result<Receipt, Reject> {
        a.check(self.m, self.k)?;
        b.check(self.k, self.n)?;
        let mut out = Vec::new();
        out.try_reserve_exact(self.output_bytes)
            .map_err(|_| Reject::Allocation)?;
        if out.capacity() != self.output_bytes {
            return Err(Reject::OutputCapacity);
        }
        out.resize(self.output_bytes, 0);
        for jj in (0..self.n).step_by(TJ) {
            for ii in (0..self.m).step_by(TI) {
                for kk in (0..self.k).step_by(TK) {
                    for j in jj..(jj + TJ).min(self.n) {
                        for k in kk..(kk + TK).min(self.k) {
                            let bv = read(b.bytes, j * self.k + k);
                            for i in ii..(ii + TI).min(self.m) {
                                let av = read(a.bytes, k * self.m + i);
                                let index = j * self.m + i;
                                // Separate operators: do not change to mul_add/reassociate.
                                let product = av * bv;
                                let value = read(&out, index) + product;
                                out[index * 8..index * 8 + 8].copy_from_slice(&value.to_le_bytes());
                            }
                        }
                    }
                }
            }
        }
        for lane in out.as_chunks_mut::<8>().0 {
            let value = f64::from_le_bytes(*lane);
            // With separate mul/add, nonfinite accumulator cannot recover finite.
            if !value.is_finite() {
                return Err(Reject::NonFiniteOutput);
            }
            if value == 0. {
                lane.fill(0);
            } // Declared canonical zero result.
        }
        Ok(Receipt {
            plan: self,
            output: out,
            scratch_heap_bytes: 0,
            copied_input_bytes: 0,
            scale_multiplier_2pow_minus53: 4 * self.k,
            additive_multiplier_2pow_minus1075: 4 * self.k,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OrdinaryQuote {
    pub(crate) shape: [usize; 2],
    pub(crate) inner: usize,
    pub(crate) work: usize,
    pub(crate) output_bytes: usize,
    pub(crate) borrowed_input_bytes: usize,
}
impl From<Plan> for OrdinaryQuote {
    fn from(p: Plan) -> Self {
        Self {
            shape: [p.m, p.n],
            inner: p.k,
            work: p.work,
            output_bytes: p.output_bytes,
            borrowed_input_bytes: p.borrowed_input_bytes,
        }
    }
}
#[cfg(test)]
pub(crate) struct OrdinaryResult {
    pub(crate) quote: OrdinaryQuote,
    pub(crate) output: Vec<u8>,
    pub(crate) scratch_heap_bytes: usize,
    pub(crate) copied_input_bytes: usize,
    pub(crate) scale_multiplier_2pow_minus53: usize,
    pub(crate) additive_multiplier_2pow_minus1075: usize,
}
fn checked_plan(
    a: (usize, usize),
    b: (usize, usize),
    budget: usize,
    output_limit: usize,
) -> Result<Plan, Reject> {
    let p = Plan::new(Profile::OrdinaryF64V1, a, b, budget)?;
    if p.output_bytes > output_limit {
        return Err(Reject::OutputCapacity);
    }
    Ok(p)
}
pub(crate) fn ordinary_f64_v1_quote(
    a: (usize, usize),
    b: (usize, usize),
    budget: usize,
    output_limit: usize,
) -> Result<OrdinaryQuote, Reject> {
    Ok(checked_plan(a, b, budget, output_limit)?.into())
}
#[cfg(test)]
pub(crate) fn ordinary_f64_v1(
    a: (usize, usize),
    a_le: &[u8],
    b: (usize, usize),
    b_le: &[u8],
    budget: usize,
    output_limit: usize,
) -> Result<OrdinaryResult, Reject> {
    let p = checked_plan(a, b, budget, output_limit)?;
    let x = p.execute(view(a.0, a.1, a_le), view(b.0, b.1, b_le))?;
    Ok(OrdinaryResult {
        quote: x.plan.into(),
        output: x.output,
        scratch_heap_bytes: x.scratch_heap_bytes,
        copied_input_bytes: x.copied_input_bytes,
        scale_multiplier_2pow_minus53: x.scale_multiplier_2pow_minus53,
        additive_multiplier_2pow_minus1075: x.additive_multiplier_2pow_minus1075,
    })
}
// Private R6 typed storage prototype: same profile, quote, order and refusal.
// The old byte route stays only as the frozen comparator in this candidate.
// No public dispatch/representation migration until Value and VM integration.
pub(crate) struct OrdinaryTypedResult {
    pub(crate) quote: OrdinaryQuote,
    pub(crate) output: Vec<f64>,
    pub(crate) scratch_heap_bytes: usize,
    pub(crate) copied_input_bytes: usize,
    pub(crate) scale_multiplier_2pow_minus53: usize,
    pub(crate) additive_multiplier_2pow_minus1075: usize,
}

pub(crate) fn ordinary_f64_v1_typed(
    a: (usize, usize),
    a_col: &[f64],
    b: (usize, usize),
    b_col: &[f64],
    budget: usize,
    output_limit: usize,
) -> Result<OrdinaryTypedResult, Reject> {
    let p = checked_plan(a, b, budget, output_limit)?;
    // Validated canonical contiguous column-major spans are the caller's
    // obligation; length and finiteness are checked here before allocation.
    if a_col.len() != p.m * p.k || b_col.len() != p.k * p.n {
        return Err(Reject::Length);
    }
    if a_col.iter().chain(b_col).any(|x| !x.is_finite()) {
        return Err(Reject::NonFiniteInput);
    }
    let lanes = p.m * p.n;
    let mut out = Vec::new();
    out.try_reserve_exact(lanes)
        .map_err(|_| Reject::Allocation)?;
    if out.capacity() != lanes {
        return Err(Reject::OutputCapacity);
    }
    out.resize(lanes, 0.);
    for jj in (0..p.n).step_by(TJ) {
        for ii in (0..p.m).step_by(TI) {
            for kk in (0..p.k).step_by(TK) {
                for j in jj..(jj + TJ).min(p.n) {
                    for k in kk..(kk + TK).min(p.k) {
                        let bv = b_col[j * p.k + k];
                        for i in ii..(ii + TI).min(p.m) {
                            let av = a_col[k * p.m + i];
                            let index = j * p.m + i;
                            // Explicit separate operators, ascending k, no reassociation/FMA.
                            let product = av * bv;
                            out[index] += product;
                        }
                    }
                }
            }
        }
    }
    for x in &mut out {
        if !x.is_finite() {
            return Err(Reject::NonFiniteOutput);
        }
        if *x == 0. {
            *x = 0.;
        }
    }
    Ok(OrdinaryTypedResult {
        quote: p.into(),
        output: out,
        scratch_heap_bytes: 0,
        copied_input_bytes: 0,
        scale_multiplier_2pow_minus53: 4 * p.k,
        additive_multiplier_2pow_minus1075: 4 * p.k,
    })
}

#[cfg(test)]
fn raw(data: &str) -> Vec<u8> {
    data.split(',')
        .flat_map(|x| u64::from_str_radix(x, 16).unwrap().to_le_bytes())
        .collect()
}
#[cfg(test)]
fn view(rows: usize, cols: usize, bytes: &[u8]) -> View<'_> {
    View {
        rows,
        cols,
        strides: [1, rows],
        bytes,
    }
}

#[test]
fn f3_ordinary_exact_fraction_bound_and_serial_witnesses() {
    let mut cases = 0;
    let mut accepted = 0;
    let mut lanes = 0;
    for line in include_str!("../../validation/f3-ordinary/ordinary.tsv").lines() {
        let f: Vec<_> = line.split('\t').collect();
        let m = f[1].parse().unwrap();
        let k = f[2].parse().unwrap();
        let n = f[3].parse().unwrap();
        let a = raw(f[4]);
        let b = raw(f[5]);
        let before = (a.clone(), b.clone());
        let p = Plan::new(Profile::OrdinaryF64V1, (m, k), (k, n), WORK).unwrap();
        let r = p.execute(view(m, k, &a), view(k, n, &b));
        if f[6] == "NONFINITE" {
            assert!(matches!(r, Err(Reject::NonFiniteOutput)), "{}", f[0]);
        } else {
            let r = r.unwrap();
            assert_eq!(r.output, raw(f[6]), "{}", f[0]);
            assert_eq!(r.plan, p);
            assert_eq!(r.scratch_heap_bytes, 0);
            assert_eq!(r.copied_input_bytes, 0);
            assert_eq!(r.scale_multiplier_2pow_minus53, 4 * k);
            assert_eq!(r.additive_multiplier_2pow_minus1075, 4 * k);
            assert_eq!(r.plan.work, 2 * m * k * n + m * k + k * n + m * n);
            assert_eq!(r.plan.output_bytes, m * n * 8);
            assert_eq!(r.plan.borrowed_input_bytes, (m * k + k * n) * 8);
            accepted += 1;
            lanes += m * n;
        }
        assert_eq!((a, b), before);
        cases += 1;
    }
    assert_eq!((cases, accepted, lanes), (18, 14, 611));
    println!(
        "ordinary independent Fraction bound: {cases} cases, {accepted} admitted / {} refused, {lanes} bitwise serial lanes",
        cases - accepted
    );
}
#[test]
fn f3_ordinary_plan_capacity_layout_alias_and_replay() {
    let a = raw("3ff0000000000000,4000000000000000,4008000000000000,4010000000000000");
    let p = Plan::new(Profile::OrdinaryF64V1, (2, 2), (2, 2), WORK).unwrap();
    assert_eq!(p.work, 28);
    assert_eq!(
        Plan::new(Profile::OrdinaryF64V1, (2, 2), (2, 2), 27),
        Err(Reject::Work)
    );
    assert_eq!(Plan::new(Profile::OrdinaryF64V1, (2, 2), (2, 2), 28), Ok(p));
    let v = view(2, 2, &a);
    let y = p.execute(v, v).unwrap();
    assert_eq!(
        y.output,
        raw("401c000000000000,4024000000000000,402e000000000000,4036000000000000")
    );
    assert!(matches!(
        p.execute(
            View {
                strides: [2, 1],
                ..v
            },
            v
        ),
        Err(Reject::Layout)
    ));
    assert!(matches!(
        p.execute(
            View {
                bytes: &a[..31],
                ..v
            },
            v
        ),
        Err(Reject::Length)
    ));
    assert!(matches!(
        p.execute(View { rows: 1, ..v }, v),
        Err(Reject::Shape)
    ));
    let bad = raw("7ff8000000000000,0000000000000000,0000000000000000,0000000000000000");
    assert!(matches!(
        p.execute(view(2, 2, &bad), v),
        Err(Reject::NonFiniteInput)
    ));
    let huge = raw("7fefffffffffffff,7fefffffffffffff,7fefffffffffffff,7fefffffffffffff");
    assert!(matches!(
        p.execute(view(2, 2, &huge), v),
        Err(Reject::NonFiniteOutput)
    ));
    assert_eq!(p.execute(v, v).unwrap().output, y.output);
    assert_eq!(
        Plan::new(Profile::OrdinaryF64V1, (usize::MAX, 2), (2, 1), WORK),
        Err(Reject::Size)
    );
    assert_eq!(
        Plan::new(Profile::OrdinaryF64V1, (1000, 1), (1, 1000), WORK),
        Err(Reject::Size)
    );
    assert_eq!(
        Plan::new(Profile::OrdinaryF64V1, (2, 0), (0, 2), WORK),
        Err(Reject::Shape)
    );
}

#[test]
fn f3_ordinary_typed_frozen_byte_equivalence() {
    // Decode raw fixture once at explicit test boundary, never in typed kernel.
    fn typed(words: &str) -> Vec<f64> {
        words
            .split(',')
            .map(|w| f64::from_bits(u64::from_str_radix(w, 16).unwrap()))
            .collect()
    }
    fn bits(values: &[f64]) -> Vec<u64> {
        values.iter().map(|x| x.to_bits()).collect()
    }
    let mut admitted = 0;
    let mut refused = 0;
    let mut lanes = 0;
    for line in include_str!("../../validation/f3-ordinary/ordinary.tsv").lines() {
        let f: Vec<_> = line.split('\t').collect();
        let m: usize = f[1].parse().unwrap();
        let k: usize = f[2].parse().unwrap();
        let n: usize = f[3].parse().unwrap();
        let a = typed(f[4]);
        let b = typed(f[5]);
        let before = (bits(&a), bits(&b));
        let old_a = raw(f[4]);
        let old_b = raw(f[5]);
        let q = ordinary_f64_v1_quote((m, k), (k, n), WORK, usize::MAX).unwrap();
        let old = ordinary_f64_v1((m, k), &old_a, (k, n), &old_b, q.work, q.output_bytes);
        let new = ordinary_f64_v1_typed((m, k), &a, (k, n), &b, q.work, q.output_bytes);
        if f[6] == "NONFINITE" {
            assert!(matches!(old, Err(Reject::NonFiniteOutput)), "{}", f[0]);
            assert!(matches!(new, Err(Reject::NonFiniteOutput)), "{}", f[0]);
            refused += 1;
        } else {
            let old = old.unwrap();
            let new = new.unwrap();
            let expected = typed(f[6]);
            assert_eq!(bits(&new.output), bits(&expected), "{}", f[0]);
            assert_eq!(
                new.output
                    .iter()
                    .flat_map(|x| x.to_le_bytes())
                    .collect::<Vec<_>>(),
                old.output
            );
            assert_eq!(new.quote, old.quote);
            assert_eq!(new.quote, q);
            assert_eq!(new.output.len(), m * n);
            assert_eq!(new.output.capacity(), m * n);
            assert_eq!(new.scratch_heap_bytes, old.scratch_heap_bytes);
            assert_eq!(new.copied_input_bytes, old.copied_input_bytes);
            assert_eq!(
                new.scale_multiplier_2pow_minus53,
                old.scale_multiplier_2pow_minus53
            );
            assert_eq!(
                new.additive_multiplier_2pow_minus1075,
                old.additive_multiplier_2pow_minus1075
            );
            admitted += 1;
            lanes += m * n;
        }
        assert_eq!((bits(&a), bits(&b)), before);
        assert!(matches!(
            ordinary_f64_v1_typed((m, k), &a, (k, n), &b, q.work - 1, q.output_bytes),
            Err(Reject::Work)
        ));
        assert!(matches!(
            ordinary_f64_v1_typed((m, k), &a, (k, n), &b, q.work, q.output_bytes - 1),
            Err(Reject::OutputCapacity)
        ));
    }
    assert_eq!((admitted, refused, lanes), (14, 4, 611));
    println!("typed same-profile frozen byte equivalence: 14 admitted, 4 refused, 611 lanes");
}

#[test]
fn f3_ordinary_typed_checks_alias_and_output_cap() {
    let a = [1., 2., 3., 4.]; // column-major [[1,3],[2,4]]
    let q = ordinary_f64_v1_quote((2, 2), (2, 2), WORK, usize::MAX).unwrap();
    let r = ordinary_f64_v1_typed((2, 2), &a, (2, 2), &a, q.work, q.output_bytes).unwrap();
    assert_eq!(r.output, [7., 10., 15., 22.]);
    assert!(matches!(
        ordinary_f64_v1_typed((2, 2), &a[..3], (2, 2), &a, q.work, q.output_bytes),
        Err(Reject::Length)
    ));
    assert!(matches!(
        ordinary_f64_v1_typed(
            (2, 2),
            &[1., f64::NAN, 3., 4.],
            (2, 2),
            &a,
            q.work,
            q.output_bytes
        ),
        Err(Reject::NonFiniteInput)
    ));
    assert!(matches!(
        ordinary_f64_v1_typed(
            (2, 2),
            &a,
            (2, 2),
            &[1., 2., f64::INFINITY, 4.],
            q.work,
            q.output_bytes
        ),
        Err(Reject::NonFiniteInput)
    ));
    let r =
        ordinary_f64_v1_typed((250, 1), &[1.; 250], (1, 400), &[1.; 400], 300650, 800000).unwrap();
    assert_eq!(r.output.len(), 100000);
    assert_eq!(r.output.capacity(), 100000);
    assert!(r.output.iter().all(|&x| x.to_bits() == 1f64.to_bits()));
    assert_eq!(r.quote.work, 300650);
    assert_eq!(r.quote.output_bytes, 800000);
}
