//! Public synthetic independent CPQR reference regressions.
#![allow(dead_code)]
use super::*;
include!("public_reference_table.inc.rs");
fn hx(x: [u8; 32]) -> String {
    x.iter().map(|b| format!("{b:02x}")).collect()
}
fn lane_words(h: &Handle) -> Vec<u64> {
    h.array_f64_span()
        .unwrap()
        .iter()
        .map(|v| v.to_bits())
        .collect()
}
fn sha_words(w: &[u64]) -> String {
    let mut b = Vec::with_capacity(w.len() * 8);
    for &x in w {
        b.extend_from_slice(&x.to_le_bytes());
    }
    hx(crate::content_digest::sha256_direct(&b))
}
fn recipe(r: RecipeDef) -> Vec<u64> {
    let (m, n, p) = (r.m as usize, r.n as usize, r.p as usize);
    if r.rank1 {
        assert_eq!((m, n, p), (100000, 1, 1));
        return (0..m)
            .map(|i| {
                if r.rhs {
                    if i % 2 == 0 {
                        2.5f64.to_bits()
                    } else {
                        1.5f64.to_bits()
                    }
                } else {
                    1f64.to_bits()
                }
            })
            .collect();
    }
    assert!(m.is_multiple_of(2) && m / 2 >= n && matches!(n, 8 | 16 | 32));
    let denom = (32 * n) as i64;
    let mut state = r.seed;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    let mut rows = Vec::<Vec<i64>>::with_capacity(m / 2);
    for i in 0..m / 2 {
        let mut row = vec![0i64; n];
        if i < n {
            row[i] = (4 + i64::from(next() % 4)) * denom;
            for j in [(i + 1) % n, (i + 3) % n, (i + 5) % n] {
                if j != i {
                    row[j] = i64::from(next() % 5) - 2;
                }
            }
        } else {
            for d in [0, 3, 7] {
                row[(i + d) % n] += (i64::from(next() % 9) - 4) * (denom / 16);
            }
        }
        rows.push(row);
    }
    for (i, row) in rows.iter().take(n).enumerate() {
        assert!(
            row[i].abs()
                > row
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, v)| v.abs())
                    .sum::<i64>()
        );
    }
    // Integer dyadic inputs, no floating-point sum or random library dependence.
    let mut beta = vec![vec![0i64; p]; n];
    for row in &mut beta {
        for v in row {
            *v = i64::from(next() % 17) - 8;
        }
    }
    let mut error = Vec::<Vec<i64>>::with_capacity(m / 2);
    for _ in 0..m / 2 {
        error.push((0..p).map(|_| i64::from(next() % 17) - 8).collect());
    }
    if !r.rhs {
        (0..n)
            .flat_map(|j| (0..m).map(move |i| (i, j)))
            .map(|(i, j)| (rows[i / 2][j] as f64 / denom as f64).to_bits())
            .collect()
    } else {
        (0..p)
            .flat_map(|j| (0..m).map(move |i| (i, j)))
            .map(|(i, j)| {
                let base: i64 = rows[i / 2]
                    .iter()
                    .enumerate()
                    .map(|(k, &a)| a * beta[k][j])
                    .sum();
                let e = error[i / 2][j] * denom;
                let v = if i % 2 == 0 { base + e } else { base - e };
                assert!(v.abs() < (1i64 << 53));
                (v as f64 / (8 * denom) as f64).to_bits()
            })
            .collect()
    }
}
fn carrier_words(a: &CarrierDef) -> Vec<u64> {
    let v = if let Some(r) = a.recipe {
        assert!(a.raw.is_empty());
        recipe(r)
    } else {
        a.raw.to_vec()
    };
    assert_eq!(8 * v.len(), a.capacity as usize);
    assert_eq!(sha_words(&v), a.physical_sha);
    v
}
fn case_named(n: &str) -> &'static FactorCase {
    CASES.iter().find(|c| c.label == n).unwrap()
}
type Key = (&'static str, [u64; 2], u64, [i64; 2], bool);
#[derive(Default)]
struct Bank {
    parents: BTreeMap<&'static str, Handle>,
    views: BTreeMap<Key, Handle>,
}
fn key(a: &CarrierDef) -> Key {
    (a.owner, a.shape, a.offset, a.strides, a.view)
}
fn check_carrier(a: &CarrierDef, h: &Handle, parent: &Handle) {
    let d = h.array_descriptor().unwrap();
    let mut ax = [0u64; 8];
    ax[..2].copy_from_slice(&a.shape);
    let mut pa = [0u64; 8];
    pa[..2].copy_from_slice(&a.parent);
    let mut st = [0i64; 8];
    st[..2].copy_from_slice(&a.strides);
    assert_eq!(
        (
            d.rank,
            d.axes,
            d.logical,
            d.parent_rank,
            d.parent_axes,
            d.strides,
            d.offset_elements,
            d.backing_bytes,
            d.read_only_view
        ),
        (
            2,
            ax,
            a.shape[0] * a.shape[1],
            2,
            pa,
            st,
            a.offset,
            a.capacity,
            a.view
        )
    );
    assert!(h.shares_backing(parent));
    assert_eq!(h.same_handle(parent), !a.view);
    let original = carrier_words(a);
    let pp = parent.array_f64_span().unwrap();
    assert!(pp.iter().map(|v| v.to_bits()).eq(original.iter().copied()));
    let mut raw = Vec::with_capacity((a.shape[0] * a.shape[1]) as usize);
    for j in 0..a.shape[1] {
        for i in 0..a.shape[0] {
            let k = i128::from(a.offset)
                + i128::from(i) * i128::from(a.strides[0])
                + i128::from(j) * i128::from(a.strides[1]);
            raw.push(original[usize::try_from(k).unwrap()]);
        }
    }
    assert_eq!(sha_words(&raw), a.visible_sha);
    let contiguous = (a.shape[0] == 1 || a.strides[0] == 1)
        && (a.shape[1] == 1 || a.strides[1] == a.shape[0] as i64);
    if contiguous {
        let s = h.array_f64_span().unwrap();
        assert_eq!(s.as_ptr(), pp.as_ptr().wrapping_add(a.offset as usize));
        assert!(s.iter().map(|v| v.to_bits()).eq(raw.iter().copied()));
    } else {
        assert!(h.array_f64_span().is_err());
        for j in 0..a.shape[1] {
            for i in 0..a.shape[0] {
                assert_eq!(
                    h.array_f64_at(&[i + 1, j + 1]).unwrap().to_bits(),
                    raw[(i + j * a.shape[0]) as usize]
                );
            }
        }
    }
}
impl Bank {
    fn get(&mut self, a: &CarrierDef) -> Handle {
        if let std::collections::btree_map::Entry::Vacant(slot) = self.parents.entry(a.owner) {
            let v = carrier_words(a)
                .into_iter()
                .map(f64::from_bits)
                .collect::<Vec<_>>()
                .into_boxed_slice()
                .into_vec();
            assert_eq!(v.capacity(), v.len());
            let ptr = v.as_ptr();
            let h = Handle::dense_f64_nd(&a.parent, v).unwrap();
            assert_eq!(h.array_f64_span().unwrap().as_ptr(), ptr);
            slot.insert(h);
        }
        let parent = &self.parents[a.owner];
        let k = key(a);
        if let Some(h) = self.views.get(&k) {
            check_carrier(a, h, parent);
            return h.clone();
        }
        let mut h = parent.clone();
        if a.view {
            let pos = [a.offset % a.parent[0] + 1, a.offset / a.parent[0] + 1];
            let canonical = [1, a.parent[0] as i64];
            for i in 0..2 {
                assert_eq!(a.strides[i] % canonical[i], 0);
                let step = a.strides[i] / canonical[i];
                assert_ne!(step, 0);
                if pos[i] != 1 || a.shape[i] != a.parent[i] || step != 1 {
                    h = h.slice_nd(i as u64 + 1, pos[i], a.shape[i], step).unwrap();
                }
            }
            if h.same_handle(parent) {
                h = h.reshape_nd(&a.shape).unwrap();
            }
        }
        check_carrier(a, &h, parent);
        self.views.insert(k, h.clone());
        h
    }
    fn check(&self, a: &CarrierDef, h: &Handle) {
        check_carrier(a, h, &self.parents[a.owner]);
    }
}

fn lim(q: &QuoteDef) -> QrLimitsV1 {
    QrLimitsV1 {
        resident_bytes: q.resident,
        work: q.work,
        payload_bytes: q.payload,
        response_bytes: q.response,
    }
}
fn sorted(mut v: Vec<(&'static str, u64)>) -> Vec<(&'static str, u64)> {
    v.sort_by_key(|x| x.0);
    v
}
fn qf_vals(q: &QrFactorQuoteV1) -> Vec<(&'static str, u64)> {
    sorted(vec![
        ("full_scan", q.full_scan),
        ("visible_scale", q.visible_scale),
        ("pack_norm", q.pack_norm),
        ("affine", q.affine),
        ("candidate_norm", q.candidate_norm),
        ("candidate_select", q.candidate_select),
        ("perm_init", q.perm_init),
        ("swap_max", q.swap_max),
        ("reflector_tail_zero", q.reflector_tail_zero),
        ("tail_pack", q.tail_pack),
        ("scalar", q.scalar),
        ("trailing_apply", q.trailing_apply),
        ("source_hash", q.source_hash),
        ("factor_hash", q.factor_hash),
        ("metadata", q.metadata),
        ("poll", q.poll),
    ])
}
fn qs_vals(q: &QrSolveQuoteV1) -> Vec<(&'static str, u64)> {
    sorted(vec![
        ("scan", q.scan),
        ("normalization", q.normalization),
        ("affine", q.affine),
        ("reflector_decisions", q.reflector_decisions),
        ("apply", q.apply),
        ("residual_norm", q.residual_norm),
        ("residual_rescale", q.residual_rescale),
        ("back_terms", q.back_terms),
        ("back_cell", q.back_cell),
        ("output_init", q.output_init),
        ("scatter", q.scatter),
        ("adoption", q.adoption),
        ("metadata", q.metadata),
        ("poll", q.poll),
    ])
}
fn check_f_quote(c: &FactorCase, q: &QrFactorQuoteV1) {
    let e = &c.quote;
    assert_eq!(
        (
            q.resident_bytes,
            q.work,
            q.payload_bytes,
            q.response_bytes,
            q.poll
        ),
        (e.resident, e.work, e.payload, e.response, e.poll_max)
    );
    assert_eq!(qf_vals(q), e.charges);
    let [m, n] = c.a.shape;
    assert_eq!(
        (
            q.m,
            q.n,
            q.source_retained_full_bytes,
            q.packed_bytes,
            q.tau_bytes,
            q.permutation_bytes
        ),
        (m, n, c.a.capacity, 8 * m * n, 8 * n, 8 * n)
    );
    let src = 35 + 8 * m * n;
    let fac = 84 + 16 * n + 8 * m * n;
    let sb = (src + 9).div_ceil(64);
    let fb = (fac + 9).div_ceil(64);
    assert_eq!(
        (
            q.source_hash_bytes,
            q.source_hash_blocks,
            q.factor_hash_bytes,
            q.factor_hash_blocks
        ),
        (src, sb, fac, fb)
    );
}
fn check_s_quote(c: &FactorCase, s: &SolveDef, q: &QrSolveQuoteV1) {
    let e = &s.quote;
    assert_eq!(
        (
            q.resident_bytes,
            q.work,
            q.payload_bytes,
            q.response_bytes,
            q.poll
        ),
        (e.resident, e.work, e.payload, e.response, e.poll_max)
    );
    assert_eq!(qs_vals(q), e.charges);
    let [m, n] = c.a.shape;
    let p = s.b.shape[1];
    let shared = c.a.owner == s.b.owner;
    assert_eq!(
        (
            q.m,
            q.n,
            q.p,
            q.source_retained_full_bytes,
            q.packed_bytes,
            q.tau_bytes,
            q.permutation_bytes
        ),
        (m, n, p, c.a.capacity, 8 * m * n, 8 * n, 8 * n)
    );
    assert_eq!(
        (
            q.rhs_owner_shared_with_retained_a,
            q.rhs_full_bytes,
            q.rhs_additional_resident_bytes,
            q.scratch_bytes,
            q.output_bytes,
            q.residual_bytes
        ),
        (
            shared,
            s.b.capacity,
            if shared { 0 } else { s.b.capacity },
            8 * m,
            8 * n * p,
            8 * p
        )
    );
}
fn count_values(c: &QrCountsV1) -> Vec<(&'static str, u64)> {
    let a = &c.arithmetic;
    let v = vec![
        ("owner_scan_words", c.owner_scan_words),
        ("visible_scale_words", c.visible_scale_words),
        ("normalization_attempts", c.normalization_attempts),
        ("normalized_words", c.normalized_words),
        ("norm_calls", c.norm_calls),
        ("norm_max_words", c.norm_max_words),
        ("norm_scaled_words", c.norm_scaled_words),
        ("norm_zero_returns", c.norm_zero_returns),
        ("candidate_norms", c.candidate_norms),
        ("pivot_comparisons", c.pivot_comparisons),
        ("full_column_swap_pairs", c.full_column_swap_pairs),
        ("permutation_swaps", c.permutation_swaps),
        ("identity_reflectors", c.identity_reflectors),
        ("nontrivial_reflectors", c.nontrivial_reflectors),
        ("pivots_completed", c.pivots_completed),
        (
            "identity_applications_skipped",
            c.identity_applications_skipped,
        ),
        ("reflector_applications", c.reflector_applications),
        ("back_rows_completed", c.back_rows_completed),
        ("scatter_words", c.scatter_words),
        ("staged_columns", c.staged_columns),
        ("arithmetic.normalize_divide", a.normalize_divide),
        ("arithmetic.norm_divide", a.norm_divide),
        ("arithmetic.norm_square", a.norm_square),
        ("arithmetic.norm_add", a.norm_add),
        ("arithmetic.norm_sqrt", a.norm_sqrt),
        ("arithmetic.norm_rescale", a.norm_rescale),
        ("arithmetic.rank_threshold", a.rank_threshold),
        ("arithmetic.reflector_v0", a.reflector_v0),
        ("arithmetic.reflector_tail_divide", a.reflector_tail_divide),
        ("arithmetic.reflector_tau_ratio", a.reflector_tau_ratio),
        (
            "arithmetic.reflector_tau_subtract",
            a.reflector_tau_subtract,
        ),
        ("arithmetic.reflector_dot_product", a.reflector_dot_product),
        ("arithmetic.reflector_dot_add", a.reflector_dot_add),
        ("arithmetic.reflector_gamma", a.reflector_gamma),
        (
            "arithmetic.reflector_head_subtract",
            a.reflector_head_subtract,
        ),
        (
            "arithmetic.reflector_tail_product",
            a.reflector_tail_product,
        ),
        (
            "arithmetic.reflector_tail_subtract",
            a.reflector_tail_subtract,
        ),
        ("arithmetic.residual_rescale", a.residual_rescale),
        ("arithmetic.back_product", a.back_product),
        ("arithmetic.back_add", a.back_add),
        ("arithmetic.back_numerator", a.back_numerator),
        ("arithmetic.back_divide", a.back_divide),
    ];
    sorted(
        v.into_iter()
            .filter(|x| x.1 != 0)
            .map(|(k, v)| (k, v as u64))
            .collect(),
    )
}
fn extra_values(c: &QrCountsV1) -> [u64; 16] {
    [
        c.polls,
        c.affine_reads,
        c.tail_zero_words,
        c.output_init_words,
        c.source_hash_bytes,
        c.factor_hash_bytes,
        c.packed_capacity_bytes,
        c.tau_capacity_bytes,
        c.perm_capacity_bytes,
        c.scratch_capacity_bytes,
        c.x_capacity_bytes,
        c.residual_capacity_bytes,
        c.output_adopt_scan_words,
        c.residual_adopt_scan_words,
        c.output_adoptions,
        c.residual_adoptions,
    ]
    .map(u64::from)
}
fn tail_words(m: u64, n: u64) -> u64 {
    (0..n).map(|k| m - k - 1).sum()
}
fn check_factor(c: &FactorCase, f: &DenseQrFactorV1, a: &Handle, bank: &Bank) {
    let e = c.expected.success.unwrap();
    let [m, n] = c.a.shape;
    assert_eq!(
        (f.m(), f.n(), f.shape(), f.numerical_rank()),
        (m, n, [m, n], n)
    );
    assert_eq!(
        (f.algorithm(), f.profile(), f.condition_status()),
        (
            "dense-qr-cp-householder-v1",
            "ordinary-f64-v1",
            "not_estimated"
        )
    );
    assert_eq!(
        (
            f.scale().to_bits(),
            f.initial_max_norm().to_bits(),
            f.rank_threshold().to_bits()
        ),
        (e.scale, e.initial_max, e.threshold)
    );
    assert_eq!(hx(f.source_digest()), e.source_id);
    assert_eq!(hx(f.factor_digest()), e.factor_id);
    assert_eq!(f.source_descriptor(), a.array_descriptor().unwrap());
    assert!(f.source_same_handle(a));
    assert!(f.source_shares_backing(a));
    assert!(f.source_handle().same_handle(a));
    assert!(f.source_shares_backing(&bank.parents[c.a.owner]));
    bank.check(&c.a, a);
    let (w, t, p) = f.0.packed.witness();
    let raw = w.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    let tau = t.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    assert_eq!(sha_words(&raw), e.packed_sha);
    assert_eq!(sha_words(&tau), e.tau_sha);
    assert_eq!(sha_words(p), e.perm_sha);
    assert_eq!(tau, e.tau);
    assert_eq!(p, e.perm);
    if !e.packed.is_empty() {
        assert_eq!(raw, e.packed);
    }
    for &(i, w) in e.packed_sample {
        assert_eq!(raw[i], w);
    }
}
fn check_f_receipt(c: &FactorCase, r: &QrFactorReceiptV1) {
    let e = c.expected.success.unwrap();
    let [m, n] = c.a.shape;
    assert_eq!(count_values(&r.counts), c.expected.counts);
    let x = [
        e.poll_actual,
        2 * m * n,
        tail_words(m, n),
        0,
        e.source_bytes,
        e.factor_bytes,
        8 * m * n,
        8 * n,
        8 * n,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    assert_eq!(extra_values(&r.counts), x);
    assert_eq!(
        (
            r.reserved_work,
            r.source_retained_full_bytes,
            r.packed_bytes,
            r.tau_bytes,
            r.permutation_bytes,
            r.factor_numeric_resident_bytes
        ),
        (
            c.quote.work,
            c.a.capacity,
            8 * m * n,
            8 * n,
            8 * n,
            c.quote.resident
        )
    );
}
fn descriptor_owned(h: &Handle, shape: [u64; 2], bytes: u64) {
    let d = h.array_descriptor().unwrap();
    let mut axes = [0u64; 8];
    axes[..2].copy_from_slice(&shape);
    let mut st = [0i64; 8];
    st[0] = 1;
    st[1] = shape[0] as i64;
    assert_eq!(
        (
            d.rank,
            d.axes,
            d.logical,
            d.parent_rank,
            d.parent_axes,
            d.strides,
            d.offset_elements,
            d.backing_bytes,
            d.read_only_view
        ),
        (2, axes, shape[0] * shape[1], 2, axes, st, 0, bytes, false)
    );
}
fn check_outputs(
    s: &SolveDef,
    x: &Handle,
    r: &Handle,
    a: &Handle,
    b: &Handle,
) -> (Vec<u64>, Vec<u64>) {
    let e = s.expected.success.unwrap();
    descriptor_owned(x, e.shape, 8 * e.shape[0] * e.shape[1]);
    descriptor_owned(r, e.res_shape, 8 * e.res_shape[0] * e.res_shape[1]);
    for z in [x, r] {
        assert!(
            !z.shares_backing(a) && !z.shares_backing(b) && !z.same_handle(a) && !z.same_handle(b)
        );
    }
    assert!(!x.shares_backing(r) && !x.same_handle(r));
    let xx = lane_words(x);
    let rr = lane_words(r);
    assert_eq!(sha_words(&xx), e.x_sha);
    assert_eq!(sha_words(&rr), e.res_sha);
    if !e.x.is_empty() {
        assert_eq!(xx, e.x);
    }
    for &(i, w) in e.x_sample {
        assert_eq!(xx[i], w);
    }
    assert_eq!(rr, e.res);
    (xx, rr)
}
fn check_s_receipt(c: &FactorCase, s: &SolveDef, r: &QrSolveReceiptV1) {
    let e = s.expected.success.unwrap();
    let [m, n] = c.a.shape;
    let p = s.b.shape[1];
    let shared = c.a.owner == s.b.owner;
    assert_eq!(count_values(&r.counts), s.expected.counts);
    let x = [
        e.poll_actual,
        m * p,
        0,
        n * p,
        0,
        0,
        0,
        0,
        0,
        8 * m,
        8 * n * p,
        8 * p,
        n * p,
        p,
        1,
        1,
    ];
    assert_eq!(extra_values(&r.counts), x);
    assert_eq!(
        (
            r.reserved_work,
            r.rhs_owner_shared_with_retained_a,
            r.rhs_full_bytes,
            r.rhs_additional_resident_bytes,
            r.scratch_bytes,
            r.output_bytes,
            r.residual_bytes,
            r.solve_numeric_resident_bytes
        ),
        (
            s.quote.work,
            shared,
            s.b.capacity,
            if shared { 0 } else { s.b.capacity },
            8 * m,
            8 * n * p,
            8 * p,
            s.quote.resident
        )
    );
}
fn check_s_ok(
    c: &FactorCase,
    s: &SolveDef,
    r: &QrSolveReceiptV1,
    x: &Handle,
    res: &Handle,
    a: &Handle,
    b: &Handle,
) -> (Vec<u64>, Vec<u64>) {
    check_s_receipt(c, s, r);
    let (v, w) = check_outputs(s, x, res, a, b);

    (v, w)
}
fn coords(e: &QrErrorV1) -> CoordsDef {
    CoordsDef {
        physical_word: e.physical_word,
        row: e.row,
        col: e.col,
        pivot: e.pivot,
        rhs_col: e.rhs_col,
        term: e.term,
    }
}
fn no_coords() -> CoordsDef {
    CoordsDef {
        physical_word: None,
        row: None,
        col: None,
        pivot: None,
        rhs_col: None,
        term: None,
    }
}
fn diag_expect(
    d: OracleDiag,
    stage: QrStageV1,
) -> (&'static str, QrPhaseV1, &'static str, CoordsDef) {
    use QrPhaseV1::*;
    let mut x = no_coords();
    match (stage, d.phase, d.reason) {
        (QrStageV1::Factor, "SourceColumn", "zero_matrix") => {
            ("R_A04_QR_ZERO_SCALE", SourceColumnChunk, "scale", x)
        }
        (QrStageV1::Factor, "PackColumn", r) => {
            x.row = d.row;
            x.col = d.column;
            let code = if r == "normalization_erasure" {
                "R_A04_QR_A_NORMALIZATION_ERASURE"
            } else {
                assert_eq!(r, "nonfinite_arithmetic");
                "R_A04_QR_A_NORMALIZATION_NONFINITE"
            };
            (code, PackColumnChunk, d.op, x)
        }
        (QrStageV1::Factor, "Pivot", "rank_threshold") => {
            x.col = d.column;
            x.pivot = d.pivot;
            (
                "R_A04_QR_RANK_DEFICIENT",
                PivotDecision,
                "pivot_norm_le_threshold",
                x,
            )
        }
        (QrStageV1::Solve, "NormalizeColumn", r) => {
            x.row = d.row;
            x.rhs_col = d.column;
            let code = if r == "normalization_erasure" {
                "R_A04_QR_B_NORMALIZATION_ERASURE"
            } else {
                assert_eq!(r, "nonfinite_arithmetic");
                "R_A04_QR_B_NORMALIZATION_NONFINITE"
            };
            (code, NormalizeChunk, d.op, x)
        }
        (QrStageV1::Solve, "ApplyReflector", "nonfinite_arithmetic") => {
            x.row = d.row;
            x.rhs_col = d.column;
            x.pivot = d.pivot;
            let phase = if matches!(d.op, "reflector_dot_product" | "reflector_dot_add") {
                ApplyDotChunk
            } else {
                ApplyUpdateChunk
            };
            ("R_A04_QR_SOLVE_NONFINITE", phase, d.op, x)
        }
        (QrStageV1::Solve, "ResidualNorm", r) => {
            x.rhs_col = d.column;
            let phase = if d.op == "residual_rescale" {
                ResidualFinalize
            } else {
                x.row = d.row;
                ResidualSumChunk
            };
            let code = if r == "residual_erasure" {
                "R_A04_QR_RESIDUAL_ERASURE"
            } else {
                assert_eq!(r, "nonfinite_arithmetic");
                "R_A04_QR_RESIDUAL_NONFINITE"
            };
            (code, phase, d.op, x)
        }
        (QrStageV1::Solve, "BackRow", "nonfinite_arithmetic") => {
            x.row = d.row;
            x.rhs_col = d.column;
            let phase = if matches!(d.op, "back_product" | "back_add") {
                x.term = d.pivot;
                BackTermChunk
            } else {
                BackRow
            };
            ("R_A04_QR_SOLVE_NONFINITE", phase, d.op, x)
        }
        _ => panic!("unmapped frozen numeric diagnostic {d:?} {stage:?}"),
    }
}
fn check_diag(e: &QrErrorV1, d: OracleDiag, stage: QrStageV1) {
    let (code, phase, op, x) = diag_expect(d, stage);
    assert_eq!(
        (e.code, e.stage, e.phase, e.operation, e.raw_word, coords(e)),
        (code, stage, phase, Some(op), d.raw, x)
    );
    assert_eq!(u64::from(e.counts_prefix.polls), d.poll_actual);
}
fn check_f_error(c: &FactorCase, e: &QrErrorV1) {
    let d = c.expected.failure.unwrap();
    check_diag(e, d, QrStageV1::Factor);
    let cn = &e.counts_prefix;
    assert_eq!(count_values(cn), c.expected.counts);
    let [m, n] = c.a.shape;
    let allocated = d.phase != "SourceColumn";
    let p = u64::from(allocated);
    let expected = [
        d.poll_actual,
        u64::from(cn.visible_scale_words + cn.normalization_attempts),
        tail_words(m, u64::from(cn.pivots_completed)),
        0,
        35 + 8 * m * n,
        0,
        p * 8 * m * n,
        p * 8 * n,
        p * 8 * n,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    assert_eq!(extra_values(cn), expected);
}
fn check_s_error(c: &FactorCase, s: &SolveDef, e: &QrErrorV1) {
    let d = s.expected.failure.unwrap();
    check_diag(e, d, QrStageV1::Solve);
    let cn = &e.counts_prefix;
    assert_eq!(count_values(cn), s.expected.counts);
    let [m, n] = c.a.shape;
    let p = s.b.shape[1];
    let expected = [
        d.poll_actual,
        u64::from(cn.normalization_attempts),
        0,
        n * d.staged.unwrap(),
        0,
        0,
        0,
        0,
        0,
        8 * m,
        8 * n * p,
        8 * p,
        0,
        0,
        0,
        0,
    ];
    assert_eq!(extra_values(cn), expected);
}
fn check_admission(e: &QrErrorV1, stage: QrStageV1, code: &str, polls: u64) {
    assert_eq!(
        (e.stage, e.code, e.phase, e.operation, e.raw_word, coords(e)),
        (stage, code, QrPhaseV1::Admission, None, None, no_coords())
    );
    assert!(count_values(&e.counts_prefix).is_empty());
    let mut x = [0u64; 16];
    x[0] = polls;
    assert_eq!(extra_values(&e.counts_prefix), x);
}
#[test]
fn actual_public_cpqr_independent_reference_corpus() {
    assert_eq!(CASES.len(), 25);
    let flag = AtomicBool::new(false);
    let (mut good_f, mut bad_f, mut good_s, mut bad_s) = (0, 0, 0, 0);
    for c in CASES {
        let mut bank = Bank::default();
        let a = bank.get(&c.a);
        let q = factor_quote(&a).unwrap();
        check_f_quote(c, &q);
        if c.a.shape == [100000, 1] {
            let l = lim(&c.quote);
            for (code, short) in [
                (
                    "R_A04_QR_BACKING_LIMIT",
                    QrLimitsV1 {
                        resident_bytes: l.resident_bytes - 1,
                        ..l
                    },
                ),
                (
                    "R_A04_QR_WORK_LIMIT",
                    QrLimitsV1 {
                        work: l.work - 1,
                        ..l
                    },
                ),
                (
                    "R_A04_QR_PAYLOAD_LIMIT",
                    QrLimitsV1 {
                        payload_bytes: l.payload_bytes - 1,
                        ..l
                    },
                ),
            ] {
                check_admission(
                    &factor(&a, short, &flag).err().unwrap(),
                    QrStageV1::Factor,
                    code,
                    1,
                );
            }
        }
        let attempt = factor(&a, lim(&c.quote), &flag);
        bank.check(&c.a, &a);
        let (f, r) = if c.expected.failure.is_some() {
            let e = attempt.err().unwrap();
            check_f_error(c, &e);
            bad_f += 1;
            continue;
        } else {
            attempt.unwrap_or_else(|e| panic!("{} {e:?}", c.label))
        };
        check_factor(c, &f, &a, &bank);
        check_f_receipt(c, &r);
        good_f += 1;
        let clone = f.clone();
        assert!(Arc::ptr_eq(&f.0, &clone.0));
        let mut previous = Vec::<(Handle, Handle, Vec<u64>, Vec<u64>)>::new();
        for s in c.solves {
            let b = bank.get(&s.b);
            let q = clone.solve_quote(&b).unwrap();
            check_s_quote(c, s, &q);
            if c.a.shape == [100000, 1] {
                let l = lim(&s.quote);
                for (code, short) in [
                    (
                        "R_A04_QR_BACKING_LIMIT",
                        QrLimitsV1 {
                            resident_bytes: l.resident_bytes - 1,
                            ..l
                        },
                    ),
                    (
                        "R_A04_QR_WORK_LIMIT",
                        QrLimitsV1 {
                            work: l.work - 1,
                            ..l
                        },
                    ),
                    (
                        "R_A04_QR_PAYLOAD_LIMIT",
                        QrLimitsV1 {
                            payload_bytes: l.payload_bytes - 1,
                            ..l
                        },
                    ),
                ] {
                    check_admission(
                        &f.solve(&b, short, &flag).err().unwrap(),
                        QrStageV1::Solve,
                        code,
                        1,
                    );
                }
            }
            let result = clone.solve(&b, lim(&s.quote), &flag);
            bank.check(&s.b, &b);
            check_factor(c, &f, &a, &bank);
            if s.expected.failure.is_some() {
                let e = result.err().unwrap();
                check_s_error(c, s, &e);
                bad_s += 1;
            } else {
                let ((x, res), r) =
                    result.unwrap_or_else(|e| panic!("{} {} {e:?}", c.label, s.label));
                let (v, w) = check_s_ok(c, s, &r, &x, &res, &a, &b);
                previous.push((x, res, v, w));
                good_s += 1;
            }
            for (x, r, v, w) in &previous {
                assert_eq!(lane_words(x), *v);
                assert_eq!(lane_words(r), *w);
            }
        }
    }
    assert_eq!((good_f, bad_f, good_s, bad_s), (20, 5, 32, 7));
}
#[test]
fn actual_public_qr_probe_order_caps_and_atomic_pair() {
    let c = case_named("two-full-column-swaps-nonzero-ls");
    let mut bank = Bank::default();
    let a = bank.get(&c.a);
    let s = &c.solves[2];
    let b = bank.get(&s.b);
    let flag = AtomicBool::new(false);
    let cv = |x: Coords| CoordsDef {
        physical_word: x.physical_word,
        row: x.row,
        col: x.col,
        pivot: x.pivot,
        rhs_col: x.rhs_col,
        term: x.term,
    };
    let mut seen = 0;
    let (f, r) = factor_with_probe(&a, lim(&c.quote), &mut |p, at| {
        let e = F_POLLS[seen];
        assert_eq!((format!("{p:?}"), cv(at)), (e.phase.to_owned(), e.coords));
        seen += 1;
        false
    })
    .unwrap();
    assert_eq!(seen, 53);
    check_factor(c, &f, &a, &bank);
    check_f_receipt(c, &r);
    let mut seen = 0;
    let ((x, res), rr) = f
        .solve_with_probe(&b, lim(&s.quote), &mut |p, at| {
            let e = S2_POLLS[seen];
            assert_eq!((format!("{p:?}"), cv(at)), (e.phase.to_owned(), e.coords));
            seen += 1;
            false
        })
        .unwrap();
    assert_eq!(seen, 49);
    let (v, w) = check_s_ok(c, s, &rr, &x, &res, &a, &b);
    for phase in [
        QrPhaseV1::BeforeAdoptX,
        QrPhaseV1::AfterAdoptX,
        QrPhaseV1::BeforeAdoptResidual,
        QrPhaseV1::AfterAdoptResidual,
        QrPhaseV1::Commit,
    ] {
        let e = f
            .solve_with_probe(&b, lim(&s.quote), &mut |p, _| p == phase)
            .err()
            .unwrap();
        assert_eq!((e.code, e.phase), ("R_CANCELLED", phase));
        assert_eq!(lane_words(&x), v);
        assert_eq!(lane_words(&res), w);
        check_factor(c, &f, &a, &bank);
    }
    let e = factor_with_probe(&a, lim(&c.quote), &mut |p, _| p == QrPhaseV1::Commit)
        .err()
        .unwrap();
    assert_eq!((e.code, e.phase), ("R_CANCELLED", QrPhaseV1::Commit));
    let ((x2, r2), rc) = f.solve(&b, lim(&s.quote), &flag).unwrap();
    assert_eq!(check_s_ok(c, s, &rc, &x2, &r2, &a, &b), (v, w));
    let square = Handle::dense_f64_nd(&[256, 256], vec![1.0; 256 * 256]).unwrap();
    check_admission(
        &factor_quote(&square).err().unwrap(),
        QrStageV1::Factor,
        "R_A04_QR_WORK_LIMIT",
        0,
    );
    assert!(Handle::dense_f64_nd(&[100001, 1], vec![1.; 100001]).is_err());
}
