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
#[derive(Clone, Copy)]
struct View<'a> {
    rows: usize,
    cols: usize,
    strides: [usize; 2],
    bytes: &'a [u8],
}
struct Receipt {
    plan: Plan,
    output: Vec<u8>,
    scratch_heap_bytes: usize,
    copied_input_bytes: usize,
    // Coefficient numerators, exponents fixed by profile, no float bound overflow.
    scale_multiplier_2pow_minus53: usize,
    additive_multiplier_2pow_minus1075: usize,
}
fn read(bytes: &[u8], i: usize) -> f64 {
    f64::from_le_bytes(bytes[i * 8..i * 8 + 8].try_into().unwrap())
}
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
#[cfg(test)]
fn raw(data: &str) -> Vec<u8> {
    data.split(',')
        .flat_map(|x| u64::from_str_radix(x, 16).unwrap().to_le_bytes())
        .collect()
}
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
