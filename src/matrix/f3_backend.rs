//! Private F3 ABI slice: real exact backend. Not public dispatch.
use super::{
    LIMIT, Matrix, WORK,
    contraction::{Grid, ceil_log},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Backend {
    CertifiedReference,
    BlockedExactF64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refusal {
    Shape,
    Size,
    Work,
    NonFinite,
    ProofDomain,
    Reference,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Proof {
    Reference,
    Zero,
    ExactGrid { lo: usize, top: usize },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Plan {
    backend: Backend,
    m: usize,
    k: usize,
    n: usize,
    work: usize,
    output_bytes: usize,
}
#[derive(Debug)]
struct Receipt {
    output: Matrix,
    plan: Plan,
    proof: Proof,
    scratch_heap_bytes: Option<usize>,
}
const TI: usize = 16;
const TJ: usize = 32;
const TK: usize = 32;
impl Plan {
    fn new(backend: Backend, a: (usize, usize), b: (usize, usize)) -> Result<Self, Refusal> {
        let (m, k) = a;
        let (p, n) = b;
        if k != p || m == 0 || k == 0 || n == 0 {
            return Err(Refusal::Shape);
        }
        for (r, c) in [a, b, (m, n)] {
            if r.checked_mul(c).filter(|&s| s <= LIMIT).is_none() {
                return Err(Refusal::Size);
            }
        }
        let lanes = m.checked_mul(n).ok_or(Refusal::Size)?;
        let work = lanes
            .checked_mul(k)
            .filter(|&w| w <= WORK)
            .ok_or(Refusal::Work)?;
        let output_bytes = lanes
            .checked_mul(std::mem::size_of::<f64>())
            .ok_or(Refusal::Size)?;
        Ok(Self {
            backend,
            m,
            k,
            n,
            work,
            output_bytes,
        })
    }
    fn execute(&self, a: &Matrix, b: &Matrix) -> Result<Receipt, Refusal> {
        if a.dims() != (self.m, self.k) || b.dims() != (self.k, self.n) {
            return Err(Refusal::Shape);
        }
        // Matrix::IndexMut is public; don't assume prior construction preserved finiteness.
        if a.values().iter().chain(b.values()).any(|x| !x.is_finite()) {
            return Err(Refusal::NonFinite);
        }
        match self.backend {
            Backend::CertifiedReference => {
                let output = a.product(b).map_err(|_| Refusal::Reference)?;
                Ok(Receipt {
                    output,
                    plan: *self,
                    proof: Proof::Reference,
                    scratch_heap_bytes: None,
                })
            }
            Backend::BlockedExactF64 => {
                // Data-dependent proof redone on every invocation, before allocation.
                let g = Grid::of(a).times(Grid::of(b));
                let proof = if g.hi == 0 {
                    Proof::Zero
                } else {
                    let top = g.hi + ceil_log(self.k);
                    if g.lo < 1074 || top - g.lo > 53 || top > 3172 {
                        return Err(Refusal::ProofDomain);
                    }
                    Proof::ExactGrid { lo: g.lo, top }
                };
                let mut out = vec![0.; self.m * self.n];
                if proof != Proof::Zero {
                    for ii in (0..self.m).step_by(TI) {
                        for jj in (0..self.n).step_by(TJ) {
                            for kk in (0..self.k).step_by(TK) {
                                for i in ii..(ii + TI).min(self.m) {
                                    for k in kk..(kk + TK).min(self.k) {
                                        let av = a[(i, k)];
                                        for j in jj..(jj + TJ).min(self.n) {
                                            out[i * self.n + j] += av * b[(k, j)];
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                for x in &mut out {
                    if *x == 0. {
                        *x = 0.;
                    }
                }
                let output = Matrix::new(self.m, self.n, out).map_err(|_| Refusal::ProofDomain)?;
                Ok(Receipt {
                    output,
                    plan: *self,
                    proof,
                    scratch_heap_bytes: Some(0),
                })
            }
        }
    }
}
#[test]
fn f3_exact_blocked_reference_and_independent_fixture() {
    let lane = |s: &str| {
        s.split(',')
            .map(|x| f64::from_bits(u64::from_str_radix(x, 16).unwrap()))
            .collect::<Vec<_>>()
    };
    let mut cases = 0;
    let mut lanes = 0;
    let mut accepted = 0;
    let mut accepted_lanes = 0;
    let rows = include_str!("../../validation/f3-backend/exact.tsv").lines();
    let admission = include_str!("../../validation/f3-backend/admission.tsv").lines();
    for (line, ad) in rows.zip(admission) {
        let f = line.split('\t').collect::<Vec<_>>();
        let q = ad.split('\t').collect::<Vec<_>>();
        assert_eq!(q[0].parse::<usize>().unwrap(), cases);
        let m = f[0].parse::<usize>().unwrap();
        let k = f[1].parse::<usize>().unwrap();
        let n = f[2].parse::<usize>().unwrap();
        let a = Matrix::new(m, k, lane(f[3])).unwrap();
        let b = Matrix::new(k, n, lane(f[4])).unwrap();
        let before = (a.clone(), b.clone());
        let expected = lane(f[5]).iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        let plan = Plan::new(Backend::BlockedExactF64, a.dims(), b.dims()).unwrap();
        let y = Plan::new(Backend::CertifiedReference, a.dims(), b.dims())
            .unwrap()
            .execute(&a, &b)
            .unwrap();
        assert_eq!(y.scratch_heap_bytes, None);
        assert_eq!(y.proof, Proof::Reference);
        assert_eq!(
            y.output
                .values()
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>(),
            expected,
            "reference {cases}"
        );
        let result = plan.execute(&a, &b);
        if q[1] == "REFUSE" {
            assert!(matches!(result, Err(Refusal::ProofDomain)), "case {cases}");
        } else {
            let x = result.unwrap();
            assert_eq!(x.plan, plan);
            assert_eq!(x.scratch_heap_bytes, Some(0));
            let expected_proof = if q[1] == "ZERO" {
                Proof::Zero
            } else {
                Proof::ExactGrid {
                    lo: q[2].parse().unwrap(),
                    top: q[3].parse().unwrap(),
                }
            };
            assert_eq!(x.proof, expected_proof);
            assert_eq!(x.plan.work, m * k * n);
            assert_eq!(x.plan.output_bytes, 8 * m * n);
            assert_eq!(x.output.dims(), (m, n));
            assert_eq!(
                x.output
                    .values()
                    .iter()
                    .map(|x| x.to_bits())
                    .collect::<Vec<_>>(),
                expected,
                "case {cases}"
            );
            accepted += 1;
            accepted_lanes += m * n;
        }
        assert_eq!((a, b), before);
        cases += 1;
        lanes += m * n;
    }
    println!(
        "independent exact matrix cases {cases}, reference lanes {lanes}; blocked admitted {accepted}, exact lanes {accepted_lanes}, refused {}",
        cases - accepted
    );
    assert_eq!((cases, accepted), (13, 10));
}
#[test]
fn f3_explicit_refusal_and_plan_replay_no_fallback() {
    let a = Matrix::new(1, 3, vec![1., 2., 3.]).unwrap();
    let b = Matrix::new(3, 1, vec![1., 1., 1.]).unwrap();
    let p = Plan::new(Backend::BlockedExactF64, a.dims(), b.dims()).unwrap();
    assert_eq!(p.execute(&a, &b).unwrap().output.values(), &[6.]);
    let other = Matrix::new(1, 3, vec![1e16, 1., -1e16]).unwrap();
    assert_eq!(other.product(&b).unwrap().values(), &[1.]);
    assert!(matches!(p.execute(&other, &b), Err(Refusal::ProofDomain)));
    assert_eq!(p.execute(&a, &b).unwrap().output.values(), &[6.]);
    assert!(matches!(
        p.execute(&a, &Matrix::new(1, 1, vec![1.]).unwrap()),
        Err(Refusal::Shape)
    ));
    let mut damaged = a.clone();
    damaged[(0, 0)] = f64::NAN;
    assert!(matches!(p.execute(&damaged, &b), Err(Refusal::NonFinite)));
    assert_eq!(
        Plan::new(Backend::BlockedExactF64, (1000, 1), (1, 1000)),
        Err(Refusal::Size)
    );
    assert_eq!(
        Plan::new(Backend::BlockedExactF64, (usize::MAX, 2), (2, 1)),
        Err(Refusal::Size)
    );
    assert_eq!(
        Plan::new(Backend::BlockedExactF64, (2, 3), (4, 2)),
        Err(Refusal::Shape)
    );
    let u = Matrix::new(1, 1, vec![f64::from_bits(1)]).unwrap();
    let v = Matrix::new(1, 1, vec![0.5]).unwrap();
    let q = Plan::new(Backend::BlockedExactF64, u.dims(), v.dims()).unwrap();
    assert!(matches!(q.execute(&u, &v), Err(Refusal::ProofDomain)));
    assert!(u.product(&v).is_err());
    let same = Matrix::new(2, 2, vec![1., 2., 3., 4.]).unwrap();
    let p = Plan::new(Backend::BlockedExactF64, same.dims(), same.dims()).unwrap();
    assert_eq!(
        p.execute(&same, &same).unwrap().output.values(),
        &[7., 10., 15., 22.]
    );
}
