use super::*;
use crate::content_digest::{sha256, sha256_f64_le};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
include!("public-table.inc.rs");

fn exact_words(raw: &[u64]) -> Vec<f64> {
    raw.iter()
        .copied()
        .map(f64::from_bits)
        .collect::<Vec<_>>()
        .into_boxed_slice()
        .into_vec()
}
fn exact_vec(v: Vec<f64>) -> Vec<f64> {
    v.into_boxed_slice().into_vec()
}
fn get_owner(a: &Carrier, bank: &mut BTreeMap<&'static str, Handle>) -> Handle {
    if let Some(h) = bank.get(a.owner) {
        assert_eq!(h.array_descriptor().unwrap().axes[..2], a.parent);
        assert_eq!(
            sha256_f64_le(h.array_f64_span().unwrap()).unwrap(),
            a.physical_sha
        );
        return h.clone();
    }
    let h = Handle::dense_f64_nd(&a.parent, exact_words(a.raw)).unwrap();
    assert_eq!(
        sha256_f64_le(h.array_f64_span().unwrap()).unwrap(),
        a.physical_sha
    );
    bank.insert(a.owner, h.clone());
    h
}
fn carrier(a: &Carrier, bank: &mut BTreeMap<&'static str, Handle>) -> Handle {
    let parent = get_owner(a, bank);
    let out = if a.derived {
        let [m, _] = a.parent;
        let start_row = a.offset % m + 1;
        let start_col = a.offset / m + 1;
        let col_step = a.strides[1] / m as i64;
        assert_eq!(col_step * m as i64, a.strides[1]);
        parent
            .slice_nd(1, start_row, a.shape[0], a.strides[0])
            .unwrap()
            .slice_nd(2, start_col, a.shape[1], col_step)
            .unwrap()
    } else {
        parent.clone()
    };
    let d = out.array_descriptor().unwrap();
    assert_eq!(d.rank, 2);
    assert_eq!(d.axes[..2], a.shape);
    assert_eq!(d.parent_axes[..2], a.parent);
    assert_eq!(d.offset_elements, a.offset);
    assert_eq!(d.strides[..2], a.strides);
    assert_eq!(d.backing_bytes, 8 * a.parent[0] * a.parent[1]);
    assert!(out.shares_backing(&parent));
    out
}
fn fcounts(x: LuFactorCountsV1) -> [u64; 12] {
    [
        x.full_source_scan_words,
        x.source_visible_scale_words,
        x.normalization_attempts,
        x.normalized_coefficients,
        x.pivot_search_comparisons,
        x.pivots_completed,
        x.pivot_active_growth_checks,
        x.pivot_suffix_swaps,
        x.multiplier_divisions,
        x.coefficient_products,
        x.coefficient_subtractions,
        x.coefficient_growth_checks,
    ]
}
fn scounts(x: LuSolveCountsV1) -> [u64; 12] {
    [
        x.full_rhs_scan_words,
        x.rhs_normalization_attempts,
        x.normalized_rhs_words,
        x.forward_pivots_completed,
        x.forward_row_swaps,
        x.forward_products,
        x.forward_subtractions,
        x.back_products,
        x.back_adds,
        x.back_numerator_subtractions,
        x.back_divisions,
        x.back_rows_completed,
    ]
}
fn bad_eq(e: LuErrorV1, x: Failure, stage: LuStageV1) {
    assert_eq!(e.code, x.code);
    assert_eq!(e.stage, stage);
    assert_eq!(format!("{:?}", e.phase), x.phase);
    assert_eq!(
        e.operation,
        Some(if x.op == "finite_owner_scan" {
            "scan"
        } else {
            x.op
        })
    );
    assert_eq!(
        (e.row, e.col, e.rhs_col, e.pivot, e.term, e.raw_word),
        (x.row, x.col, x.rhs_col, x.pivot, x.term, x.raw_word)
    );
    match e.counts_prefix {
        LuCountsPrefixV1::Factor(c) => {
            assert_eq!(stage, LuStageV1::Factor);
            assert_eq!(fcounts(c).as_slice(), x.counts);
        }
        LuCountsPrefixV1::Solve(c) => {
            assert_eq!(stage, LuStageV1::Solve);
            assert_eq!(scounts(c).as_slice(), x.counts);
        }
    }
}
fn fp(n: u64, r: u64) -> (u64, u64, u64, u64) {
    let q = n * (n - 1) / 2;
    let t = n * (n - 1) * (2 * n - 1) / 6;
    let polls = 3 + 4 * n + q + r.div_ceil(256);
    let h = |l: u64| l + 64 * (l + 9).div_ceil(64);
    let w = r
        + 23 * n * n
        + 11 * q
        + 7 * n
        + 5 * t
        + q
        + n
        + t
        + h(24 + 8 * n * n)
        + h(68 + 8 * n + 8 * n * n)
        + 1024
        + polls;
    let b = 8 * r + 8 * n * n + 8 * n;
    (b, w, b + 1536, polls)
}
fn sp(n: u64, p: u64, ra: u64, rb: u64, shared: bool) -> (u64, u64, u64, u64) {
    let q = n * (n - 1) / 2;
    let polls = 4 + p + 2 * n * p + rb.div_ceil(256);
    let w = rb + 22 * n * p + 9 * q * p + 1536 + polls;
    let b = 8 * (ra + n * n + n + (if shared { 0 } else { rb }) + n * p);
    (b, w, b + 1536, polls)
}
fn fl(q: &LuFactorQuoteV1) -> LuLimitsV1 {
    LuLimitsV1 {
        resident_bytes: q.resident_bytes,
        work: q.work,
        payload_bytes: q.payload_bytes,
        response_bytes: 0,
    }
}
fn sl(q: &LuSolveQuoteV1) -> LuLimitsV1 {
    LuLimitsV1 {
        resident_bytes: q.resident_bytes,
        work: q.work,
        payload_bytes: q.payload_bytes,
        response_bytes: 0,
    }
}
fn fq(a: &Handle) -> LuFactorQuoteV1 {
    let q = factor_quote(a).unwrap();
    let d = a.array_descriptor().unwrap();
    let (b, w, p, poll) = fp(d.axes[0], d.backing_bytes / 8);
    assert_eq!(
        (
            q.resident_bytes,
            q.work,
            q.payload_bytes,
            q.poll,
            q.response_bytes
        ),
        (b, w, p, poll, 0)
    );
    q
}
fn sq(f: &DenseLuFactorV1, a: &Handle, b: &Handle) -> LuSolveQuoteV1 {
    let q = f.solve_quote(b).unwrap();
    let ad = a.array_descriptor().unwrap();
    let bd = b.array_descriptor().unwrap();
    let (bb, w, p, poll) = sp(
        ad.axes[0],
        bd.axes[1],
        ad.backing_bytes / 8,
        bd.backing_bytes / 8,
        a.shares_backing(b),
    );
    assert_eq!(
        (
            q.resident_bytes,
            q.work,
            q.payload_bytes,
            q.poll,
            q.response_bytes
        ),
        (bb, w, p, poll, 0)
    );
    q
}
fn good_f(f: &DenseLuFactorV1, a: &Handle, q: &LuFactorQuoteV1, r: &LuFactorReceiptV1, x: FGood) {
    assert_eq!(f.source_digest(), x.source);
    assert_eq!(f.factor_digest(), x.factor);
    assert_eq!(f.scale().to_bits(), x.scale);
    assert_eq!(f.eps().to_bits(), x.eps);
    assert!(f.source_same_handle(a));
    let (pack, piv) = f.0.packed.witness();
    assert_eq!(piv, x.pivots);
    if !x.pack.is_empty() {
        assert!(pack.iter().map(|v| v.to_bits()).eq(x.pack.iter().copied()));
    }
    assert_eq!(sha256_f64_le(pack).unwrap(), x.pack_sha);
    assert_eq!(
        sha256(&piv.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<_>>()),
        x.pivot_sha
    );
    assert_eq!(fcounts(r.counts), x.counts);
    assert_eq!(
        (
            r.reserved_work,
            r.source_retained_full_bytes,
            r.packed_bytes,
            r.pivot_bytes,
            r.factor_numeric_resident_bytes
        ),
        (
            q.work,
            x.source_bytes,
            x.packed_bytes,
            x.pivot_bytes,
            x.resident
        )
    );
    assert_eq!(
        (
            r.counts.polls,
            r.counts.affine_reads,
            r.counts.source_hash_bytes,
            r.counts.factor_hash_bytes
        ),
        (
            q.poll,
            2 * q.n * q.n,
            q.source_hash_bytes,
            q.factor_hash_bytes
        )
    );
    assert_eq!(
        (
            r.counts.packed_capacity_bytes,
            r.counts.pivot_capacity_bytes
        ),
        (x.packed_bytes, x.pivot_bytes)
    );
}
fn good_s(h: &Handle, a: &Handle, b: &Handle, q: &LuSolveQuoteV1, r: &LuSolveReceiptV1, x: SGood) {
    assert!(!h.shares_backing(a));
    assert!(!h.shares_backing(b));
    let v = h.array_f64_span().unwrap();
    assert_eq!(sha256_f64_le(v).unwrap(), x.x_sha);
    if !x.x.is_empty() {
        assert!(v.iter().map(|v| v.to_bits()).eq(x.x.iter().copied()));
    }
    for &(i, expected) in x.samples {
        assert_eq!(v[i].to_bits(), expected);
    }
    assert_eq!(scounts(r.counts), x.counts);
    assert_eq!(
        (
            r.reserved_work,
            r.rhs_owner_shared_with_retained_a,
            r.rhs_full_bytes,
            r.rhs_additional_resident_bytes,
            r.output_bytes,
            r.solve_numeric_resident_bytes
        ),
        (
            q.work,
            x.shared,
            x.rhs_full,
            x.rhs_additional,
            x.output,
            x.resident
        )
    );
    assert_eq!(
        (
            r.counts.polls,
            r.counts.affine_reads,
            r.counts.output_capacity_bytes,
            r.counts.output_adopt_finite_scan,
            r.counts.output_adoptions
        ),
        (q.poll, q.n * q.p, x.output, q.n * q.p, 1)
    );
}
#[test]
fn a04_public_frozen_raw_factor_reuse_and_failures() {
    let flag = AtomicBool::new(false);
    let mut nf = 0;
    let mut ns = 0;
    for c in PUBLIC {
        assert!(c.seed.is_none());
        let mut bank = BTreeMap::new();
        let a = carrier(&c.a, &mut bank);
        let q = fq(&a);
        match c.f {
            FExpect::Bad(x) => bad_eq(
                factor(&a, fl(&q), &flag).err().unwrap(),
                x,
                LuStageV1::Factor,
            ),
            FExpect::Ok(x) => {
                let (f, r) = factor(&a, fl(&q), &flag).unwrap();
                good_f(&f, &a, &q, &r, x);
                nf += 1;
                let mut previous = Vec::new();
                for z in c.solves {
                    let b = carrier(&z.b, &mut bank);
                    let q1 = sq(&f, &a, &b);
                    match z.s {
                        SExpect::Bad(x) => bad_eq(
                            f.solve(&b, sl(&q1), &flag).err().unwrap(),
                            x,
                            LuStageV1::Solve,
                        ),
                        SExpect::Ok(x) => {
                            let (y, r1) = f.solve(&b, sl(&q1), &flag).unwrap();
                            good_s(&y, &a, &b, &q1, &r1, x);
                            previous.push((y, x.x_sha));
                            ns += 1;
                        }
                    }
                    for (h, sha) in &previous {
                        assert_eq!(&sha256_f64_le(h.array_f64_span().unwrap()).unwrap(), sha);
                    }
                    good_f(&f, &a, &q, &r, x);
                }
            }
        }
    }
    assert_eq!((nf, ns), (14, 23));
}

fn seeded(n: usize, p: usize, seed: u64) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut state = seed as u32;
    let mut next = || {
        state = 1664525u32.wrapping_mul(state).wrapping_add(1013904223);
        state
    };
    let mut a = vec![0.0; n * n];
    for i in 0..n {
        a[i * n + i] = if i == 0 {
            8.0
        } else {
            f64::from(4 + next() % 4)
        };
        for delta in [-5isize, -1, 1, 3] {
            if let Some(j) = i.checked_add_signed(delta).filter(|&j| j < n) {
                a[j * n + i] = f64::from((next() % 7) as i32 - 3) / 16.0;
            }
        }
    }
    let x = (0..n * p)
        .map(|_| f64::from((next() % 17) as i32 - 8) / 8.0)
        .collect::<Vec<_>>();
    let mut b = vec![0.0; n * p];
    for j in 0..p {
        for i in 0..n {
            b[j * n + i] = (0..n).map(|k| a[k * n + i] * x[j * n + k]).sum();
        }
    }
    (exact_vec(a), exact_vec(b), x)
}
#[test]
fn a04_public_independent_seeded_scale_raw_hashes() {
    let flag = AtomicBool::new(false);
    for c in SCALES {
        let n = c.a.shape[0] as usize;
        let z = &c.solves[0];
        let p = z.b.shape[1] as usize;
        let (av, bv, known) = seeded(n, p, c.seed.unwrap());
        assert_eq!(sha256_f64_le(&av).unwrap(), c.a.physical_sha);
        assert_eq!(sha256_f64_le(&bv).unwrap(), z.b.physical_sha);
        let a = Handle::dense_f64_nd(&c.a.shape, av).unwrap();
        let b = Handle::dense_f64_nd(&z.b.shape, bv).unwrap();
        let q = fq(&a);
        let (f, r) = factor(&a, fl(&q), &flag).unwrap();
        let FExpect::Ok(x) = c.f else {
            panic!("{}", c.label)
        };
        good_f(&f, &a, &q, &r, x);
        let q1 = sq(&f, &a, &b);
        let (y, r1) = f.solve(&b, sl(&q1), &flag).unwrap();
        let SExpect::Ok(x) = z.s else {
            panic!("{}", z.label)
        };
        good_s(&y, &a, &b, &q1, &r1, x);
        // Indep exact raw digest above is decisive; this supplementary small
        // forward-error screen is only for the well-conditioned public fixtures.
        for (v, expected) in y.array_f64_span().unwrap().iter().zip(known) {
            assert!((v - expected).abs() <= 1e-12);
        }
    }
}
#[test]
fn a04_public_exact_one_short_admission_entry_and_shape() {
    let flag = AtomicBool::new(false);
    let c = &PUBLIC[0];
    let mut bank = BTreeMap::new();
    let a = carrier(&c.a, &mut bank);
    let b = carrier(&c.solves[0].b, &mut bank);
    let q = fq(&a);
    assert_eq!(
        (q.resident_bytes, q.work, q.payload_bytes, q.poll),
        (168, 1929, 1704, 19)
    );
    let good = fl(&q);
    for (l, code) in [
        (
            LuLimitsV1 {
                resident_bytes: good.resident_bytes - 1,
                ..good
            },
            "R_A04_BACKING_LIMIT",
        ),
        (
            LuLimitsV1 {
                work: good.work - 1,
                ..good
            },
            "R_A04_WORK_LIMIT",
        ),
        (
            LuLimitsV1 {
                payload_bytes: good.payload_bytes - 1,
                ..good
            },
            "R_A04_PAYLOAD_LIMIT",
        ),
    ] {
        let e = factor(&a, l, &flag).err().unwrap();
        assert_eq!(e.code, code);
        assert_eq!(e.phase, LuPhaseV1::Admission);
        let LuCountsPrefixV1::Factor(c) = e.counts_prefix else {
            panic!()
        };
        assert_eq!(fcounts(c), [0; 12]);
        assert_eq!(c.polls, 1);
        assert_eq!((c.packed_capacity_bytes, c.pivot_capacity_bytes), (0, 0));
    }
    let (f, r) = factor(&a, good, &flag).unwrap();
    let q1 = sq(&f, &a, &b);
    assert_eq!(
        (q1.resident_bytes, q1.work, q1.payload_bytes, q1.poll),
        (216, 1644, 1752, 12)
    );
    let good1 = sl(&q1);
    for (l, code) in [
        (
            LuLimitsV1 {
                resident_bytes: good1.resident_bytes - 1,
                ..good1
            },
            "R_A04_BACKING_LIMIT",
        ),
        (
            LuLimitsV1 {
                work: good1.work - 1,
                ..good1
            },
            "R_A04_WORK_LIMIT",
        ),
        (
            LuLimitsV1 {
                payload_bytes: good1.payload_bytes - 1,
                ..good1
            },
            "R_A04_PAYLOAD_LIMIT",
        ),
    ] {
        let e = f.solve(&b, l, &flag).err().unwrap();
        assert_eq!(e.code, code);
        assert_eq!(e.phase, LuPhaseV1::Admission);
        let LuCountsPrefixV1::Solve(c) = e.counts_prefix else {
            panic!()
        };
        assert_eq!(scounts(c), [0; 12]);
        assert_eq!(c.polls, 1);
        assert_eq!(c.output_capacity_bytes, 0);
    }
    let cancelled = AtomicBool::new(true);
    let e = factor(
        &a,
        LuLimitsV1 {
            work: u64::MAX,
            ..good
        },
        &cancelled,
    )
    .err()
    .unwrap();
    assert_eq!((e.code, e.phase), ("R_CANCELLED", LuPhaseV1::Entry));
    let e = f
        .solve(
            &b,
            LuLimitsV1 {
                work: u64::MAX,
                ..good1
            },
            &cancelled,
        )
        .err()
        .unwrap();
    assert_eq!((e.code, e.phase), ("R_CANCELLED", LuPhaseV1::Entry));
    let e = factor(
        &a,
        LuLimitsV1 {
            work: u64::MAX,
            ..good
        },
        &flag,
    )
    .err()
    .unwrap();
    assert_eq!(e.code, "R_A04_CAPABILITY");
    let rank = Handle::dense_f64_nd(&[3], vec![1., 2., 3.]).unwrap();
    let rectangular = Handle::dense_f64_nd(&[3, 1], vec![1., 2., 3.]).unwrap();
    assert_eq!(factor_quote(&rank).err().unwrap().code, "R_A04_SHAPE");
    assert_eq!(
        factor_quote(&rectangular).err().unwrap().code,
        "R_A04_SHAPE"
    );
    assert_eq!(f.solve_quote(&rank).err().unwrap().code, "R_A04_SHAPE");
    let wrong = Handle::dense_f64_nd(&[2, 1], vec![1., 2.]).unwrap();
    assert_eq!(f.solve_quote(&wrong).err().unwrap().code, "R_A04_SHAPE");
    let sparse =
        Handle::csc_canonical([1, 1], vec![0, 1], vec![0], 1f64.to_le_bytes().to_vec()).unwrap();
    assert_eq!(factor_quote(&sparse).err().unwrap().code, "R_A04_TYPE");
    let n = 316usize;
    let huge = Handle::dense_f64_nd(&[n as u64, n as u64], vec![1.; n * n]).unwrap();
    assert_eq!(factor_quote(&huge).err().unwrap().code, "R_A04_WORK_LIMIT");
    let FExpect::Ok(x) = c.f else { panic!() };
    good_f(&f, &a, &q, &r, x);
    let (y, r1) = f.solve(&b, good1, &flag).unwrap();
    let SExpect::Ok(x) = c.solves[0].s else {
        panic!()
    };
    good_s(&y, &a, &b, &q1, &r1, x);
}

#[test]
fn a04_native_producer_factor_reused_in_previous_typed_consumer() {
    use super::super::{HostPlan, InputSpec, JobLimits, PlanKind, execute_stage};
    let flag = AtomicBool::new(false);
    let a = Handle::dense_f64_nd(&[3, 3], vec![0., 1., 2., 2., 1., 0., 1., 0., 4.]).unwrap();
    let eye = Handle::dense_f64_nd(&[3, 3], vec![1., 0., 0., 0., 1., 0., 0., 0., 1.]).unwrap();
    let zero = Handle::dense_f64_nd(&[1, 1], vec![0.]).unwrap();
    let p = HostPlan::compile(
        PlanKind::Branch,
        "if lt(Z,1)\nAout=gemm_f64(A,I);\nelse\nAout=A;\nend\n",
        &[
            InputSpec::dense("A", [3, 3], 72, false),
            InputSpec::dense("I", [3, 3], 72, false),
            InputSpec::dense("Z", [1, 1], 8, false),
        ],
    )
    .unwrap();
    let stage = execute_stage(
        &p,
        &vec![
            ("A".into(), a),
            ("I".into(), eye),
            ("Z".into(), zero.clone()),
        ],
        JobLimits::default(),
        &flag,
    )
    .unwrap();
    let produced = stage.get("Aout").unwrap();
    let q = fq(produced);
    let (f, r) = factor(produced, fl(&q), &flag).unwrap();
    let FExpect::Ok(expect) = PUBLIC[0].f else {
        panic!()
    };
    good_f(&f, produced, &q, &r, expect);
    let changer = HostPlan::compile(
        PlanKind::Branch,
        "if lt(Z,1)\nChanged=cow_set_f64(A,1,1,11);\nelse\nChanged=A;\nend\n",
        &[
            InputSpec::dense("A", [3, 3], 72, false),
            InputSpec::dense("Z", [1, 1], 8, false),
        ],
    )
    .unwrap();
    let edited = execute_stage(
        &changer,
        &vec![("A".into(), produced.clone()), ("Z".into(), zero.clone())],
        JobLimits::default(),
        &flag,
    )
    .unwrap();
    let changed = edited.get("Changed").unwrap();
    assert!(!f.source_shares_backing(changed));
    assert_eq!(changed.array_f64_at(&[1, 1]).unwrap(), 11.);
    drop(stage);
    drop(edited);
    let retained = f.source_handle();
    assert_eq!(retained.array_f64_at(&[1, 1]).unwrap().to_bits(), 0u64);
    let b = Handle::dense_f64_nd(&[3, 1], vec![-1., -1., 14.]).unwrap();
    let q1 = sq(&f, &retained, &b);
    let clone = f.clone();
    let (y, r1) = clone.solve(&b, sl(&q1), &flag).unwrap();
    assert_eq!(y.array_f64_span().unwrap(), &[1., -2., 3.]);
    assert_eq!(r1.counts.output_adoptions, 1);
    let consumer = HostPlan::compile(
        PlanKind::Branch,
        "if lt(Z,1)\nY=gemm_f64(A,X);\nelse\nY=X;\nend\n",
        &[
            InputSpec::dense("A", [3, 3], 72, false),
            InputSpec::dense("X", [3, 1], 24, false),
            InputSpec::dense("Z", [1, 1], 8, false),
        ],
    )
    .unwrap();
    let c = execute_stage(
        &consumer,
        &vec![("A".into(), retained), ("X".into(), y), ("Z".into(), zero)],
        JobLimits::default(),
        &flag,
    )
    .unwrap();
    assert_eq!(
        c.get("Y").unwrap().array_f64_span().unwrap(),
        b.array_f64_span().unwrap()
    );
}

#[cfg(feature = "runtime-condition-experimental")]
#[path = "normalized_lu_public.rs"]
mod normalized_lu_public;
