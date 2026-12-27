//! Public synthetic independent Cholesky reference regressions.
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
    let (n, p) = (r.n as usize, r.p as usize);
    if r.scalar {
        assert_eq!((n, p), (1, 100000));
        let v = [0.0f64, -0.0, 9., -9., 18., -18., 27., -27.];
        return if r.rhs {
            (0..p).map(|j| v[j % 8].to_bits()).collect()
        } else {
            vec![9f64.to_bits()]
        };
    }
    let mut state = r.seed;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    // Integer quarters of A, integer eighths of exact X; B /32.
    let off: Vec<i64> = (0..n - 1).map(|_| -(1 + i64::from(next() % 4))).collect();
    let diag: Vec<i64> = (0..n)
        .map(|i| {
            4 * (3 + i64::from(next() % 3))
                + if i > 0 { off[i - 1].abs() } else { 0 }
                + if i + 1 < n { off[i].abs() } else { 0 }
        })
        .collect();
    for i in 0..n {
        assert!(
            diag[i]
                > (if i > 0 { off[i - 1].abs() } else { 0 })
                    + (if i + 1 < n { off[i].abs() } else { 0 })
        );
    }
    let mut beta = vec![vec![0i64; p]; n];
    for row in &mut beta {
        for v in row {
            *v = i64::from(next() % 17) - 8;
        }
    }
    if r.rhs {
        (0..p)
            .flat_map(|j| (0..n).map(move |i| (i, j)))
            .map(|(i, j)| {
                let val = diag[i] * beta[i][j]
                    + if i > 0 {
                        off[i - 1] * beta[i - 1][j]
                    } else {
                        0
                    }
                    + if i + 1 < n {
                        off[i] * beta[i + 1][j]
                    } else {
                        0
                    };
                (val as f64 / 32.).to_bits()
            })
            .collect()
    } else {
        (0..n)
            .flat_map(|j| (0..n).map(move |i| (i, j)))
            .map(|(i, j)| {
                let v = if i == j {
                    diag[i]
                } else if i + 1 == j {
                    off[i]
                } else if j + 1 == i {
                    off[j]
                } else {
                    0
                };
                (v as f64 / 4.).to_bits()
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

fn lim(q: &QuoteDef) -> CholLimitsV1 {
    CholLimitsV1 {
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
fn qf_vals(q: &CholFactorQuoteV1) -> Vec<(&'static str, u64)> {
    sorted(vec![
        ("physical_scan", q.physical_scan),
        ("visible_scale", q.visible_scale),
        ("original_diag_guard", q.original_diag_guard),
        ("mirror_compare", q.mirror_compare),
        ("source_affine", q.source_affine),
        ("normalize_pack", q.normalize_pack),
        ("pack_affine", q.pack_affine),
        ("factor_dot_arithmetic", q.factor_dot_arithmetic),
        ("packed_dot_cursor", q.packed_dot_cursor),
        ("packed_cell_cursor", q.packed_cell_cursor),
        ("packed_col_base", q.packed_col_base),
        ("cell_arithmetic", q.cell_arithmetic),
        ("diagonal", q.diagonal),
        ("offdiag", q.offdiag),
        ("source_hash", q.source_hash),
        ("factor_hash", q.factor_hash),
        ("metadata", q.metadata),
        ("poll", q.poll),
    ])
}
fn qs_vals(q: &CholSolveQuoteV1) -> Vec<(&'static str, u64)> {
    sorted(vec![
        ("physical_scan", q.physical_scan),
        ("normalization", q.normalization),
        ("affine", q.affine),
        ("dot_arithmetic", q.dot_arithmetic),
        ("packed_term_cursor", q.packed_term_cursor),
        ("x_term_address", q.x_term_address),
        ("packed_row_setup", q.packed_row_setup),
        ("row_arithmetic", q.row_arithmetic),
        ("x_row_address", q.x_row_address),
        ("adoption", q.adoption),
        ("metadata", q.metadata),
        ("poll", q.poll),
    ])
}
fn tri(n: u64) -> u64 {
    n * (n + 1) / 2
}
fn check_f_quote(c: &FactorCase, q: &CholFactorQuoteV1) {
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
    let n = c.a.shape[0];
    assert_eq!(
        (q.n, q.source_retained_full_bytes, q.packed_bytes),
        (n, c.a.capacity, 8 * tri(n))
    );
    let src = 29 + 8 * n * n;
    let fac = 79 + 8 * tri(n);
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
fn check_s_quote(c: &FactorCase, s: &SolveDef, q: &CholSolveQuoteV1) {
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
    let n = c.a.shape[0];
    let p = s.b.shape[1];
    let shared = c.a.owner == s.b.owner;
    assert_eq!(
        (q.n, q.p, q.source_retained_full_bytes, q.packed_bytes),
        (n, p, c.a.capacity, 8 * tri(n))
    );
    assert_eq!(
        (
            q.rhs_owner_shared_with_retained_a,
            q.rhs_full_bytes,
            q.rhs_additional_resident_bytes,
            q.output_bytes
        ),
        (
            shared,
            s.b.capacity,
            if shared { 0 } else { s.b.capacity },
            8 * n * p
        )
    );
}
fn count_values(c: &CholCountsV1) -> Vec<(&'static str, u64)> {
    let a = &c.arithmetic;
    let v = vec![
        ("owner_scan_words", c.owner_scan_words),
        ("visible_scan_words", c.visible_scan_words),
        ("affine_reads", c.affine_reads),
        ("diagonal_checks", c.diagonal_checks),
        ("symmetry_checks", c.symmetry_checks),
        ("normalization_attempts", c.normalization_attempts),
        ("normalized_words", c.normalized_words),
        ("diagonal_pivots", c.diagonal_pivots),
        ("pivots_completed", c.pivots_completed),
        ("factor_cells_completed", c.factor_cells_completed),
        ("forward_rows_completed", c.forward_rows_completed),
        ("backward_rows_completed", c.backward_rows_completed),
        ("staged_columns", c.staged_columns),
        ("arithmetic.normalize_divide", a.normalize_divide),
        ("arithmetic.dot_product", a.dot_product),
        ("arithmetic.dot_add", a.dot_add),
        ("arithmetic.cell_subtract", a.cell_subtract),
        ("arithmetic.diag_ratio", a.diag_ratio),
        ("arithmetic.diag_sqrt", a.diag_sqrt),
        ("arithmetic.offdiag_divide", a.offdiag_divide),
        ("arithmetic.forward_product", a.forward_product),
        ("arithmetic.forward_add", a.forward_add),
        ("arithmetic.forward_numerator", a.forward_numerator),
        ("arithmetic.forward_divide", a.forward_divide),
        ("arithmetic.backward_product", a.backward_product),
        ("arithmetic.backward_add", a.backward_add),
        ("arithmetic.backward_numerator", a.backward_numerator),
        ("arithmetic.backward_divide", a.backward_divide),
    ];
    sorted(
        v.into_iter()
            .filter(|x| x.1 != 0)
            .map(|(k, v)| (k, v as u64))
            .collect(),
    )
}
fn extra_values(c: &CholCountsV1) -> [u64; 22] {
    [
        c.polls,
        c.source_hash_bytes,
        c.factor_hash_bytes,
        c.packed_capacity_bytes,
        c.x_capacity_bytes,
        c.output_adopt_scan_words,
        c.output_adoptions,
        c.mirror_reads,
        c.packed_cell_reads,
        c.packed_cell_writes,
        c.packed_dot_reads,
        c.factor_cursor_advances,
        c.packed_col_advances,
        c.forward_term_reads,
        c.backward_term_reads,
        c.forward_cursor_advances,
        c.backward_cursor_advances,
        c.forward_x_term_reads,
        c.backward_x_term_reads,
        c.forward_diagonal_reads,
        c.backward_diagonal_reads,
        c.backward_col_retreats,
    ]
    .map(u64::from)
}
fn check_factor(c: &FactorCase, f: &DenseCholeskyFactorV1, a: &Handle, bank: &Bank) {
    let e = c.expected.success.unwrap();
    let n = c.a.shape[0];
    assert_eq!((f.n(), f.shape()), (n, [n, n]));
    assert_eq!(
        (f.algorithm(), f.profile(), f.condition_status()),
        ("dense-chol-llt-v1", "ordinary-f64-v1", "not_estimated")
    );
    assert_eq!(
        (f.scale().to_bits(), f.threshold().to_bits()),
        (e.scale, e.threshold)
    );
    assert_eq!(hx(f.source_digest()), e.source_id);
    assert_eq!(hx(f.factor_digest()), e.factor_id);
    assert_eq!(f.source_descriptor(), a.array_descriptor().unwrap());
    assert!(f.source_same_handle(a));
    assert!(f.source_shares_backing(a));
    assert!(f.source_handle().same_handle(a));
    assert!(f.source_shares_backing(&bank.parents[c.a.owner]));
    bank.check(&c.a, a);
}
fn check_f_receipt(c: &FactorCase, r: &CholFactorReceiptV1) {
    let e = c.expected.success.unwrap();
    let n = c.a.shape[0];
    let s = tri(n);
    let t = n * (n - 1) / 2;
    let d = n * (n - 1) * (n + 1) / 6;
    assert_eq!(count_values(&r.counts), c.expected.counts);
    let x = [
        e.poll_actual,
        e.source_bytes,
        e.factor_bytes,
        8 * s,
        0,
        0,
        0,
        t,
        s,
        s,
        2 * d,
        d,
        n,
        0,
        0,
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
            r.factor_numeric_resident_bytes
        ),
        (c.quote.work, c.a.capacity, 8 * s, c.quote.resident)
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
fn check_outputs(s: &SolveDef, x: &Handle, a: &Handle, b: &Handle) -> Vec<u64> {
    let e = s.expected.success.unwrap();
    descriptor_owned(x, e.shape, 8 * e.shape[0] * e.shape[1]);
    assert!(!x.shares_backing(a) && !x.shares_backing(b) && !x.same_handle(a) && !x.same_handle(b));
    let xx = lane_words(x);
    if !e.x.is_empty() {
        assert_eq!(xx, e.x);
    }
    for &(i, w) in e.x_sample {
        assert_eq!(xx[i], w);
    }
    assert_eq!(sha_words(&xx), e.x_sha);
    xx
}
fn check_s_receipt(c: &FactorCase, s: &SolveDef, r: &CholSolveReceiptV1) {
    let e = s.expected.success.unwrap();
    let n = c.a.shape[0];
    let p = s.b.shape[1];
    let shared = c.a.owner == s.b.owner;
    let t = n * (n - 1) / 2 * p;
    let np = n * p;
    assert_eq!(count_values(&r.counts), s.expected.counts);
    let x = [
        e.poll_actual,
        0,
        0,
        0,
        8 * np,
        np,
        1,
        0,
        0,
        0,
        0,
        0,
        0,
        t,
        t,
        t,
        t,
        t,
        t,
        np,
        np,
        (n - 1) * p,
    ];
    assert_eq!(extra_values(&r.counts), x);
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
            s.quote.work,
            shared,
            s.b.capacity,
            if shared { 0 } else { s.b.capacity },
            8 * np,
            s.quote.resident
        )
    );
}
fn check_s_ok(
    c: &FactorCase,
    s: &SolveDef,
    r: &CholSolveReceiptV1,
    x: &Handle,
    a: &Handle,
    b: &Handle,
) -> Vec<u64> {
    check_s_receipt(c, s, r);
    check_outputs(s, x, a, b)
}
fn coords(e: &CholErrorV1) -> CoordsDef {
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
fn diag_expect(d: OracleDiag, stage: CholStageV1) -> (&'static str, CholPhaseV1, CoordsDef) {
    use CholPhaseV1::*;
    let mut x = no_coords();
    match (stage, d.phase, d.reason) {
        (CholStageV1::Factor, "SourceColumnChunk", "source_asymmetric") => {
            x.row = d.row;
            x.col = d.column;
            ("R_A04_CHOL_NOT_SYMMETRIC", SourceColumnChunk, x)
        }
        (CholStageV1::Factor, "SourceColumnChunk", "source_nonpositive_diagonal") => {
            x.row = d.row;
            x.col = d.column;
            ("R_A04_CHOL_DIAGONAL_NONPOSITIVE", SourceColumnChunk, x)
        }
        (CholStageV1::Factor, "PackLowerChunk", r) => {
            x.row = d.row;
            x.col = d.column;
            let code = if r == "normalization_erasure" {
                "R_A04_CHOL_A_NORMALIZATION_ERASURE"
            } else {
                assert_eq!(r, "nonfinite_arithmetic");
                "R_A04_CHOL_A_NORMALIZATION_NONFINITE"
            };
            (code, PackLowerChunk, x)
        }
        (CholStageV1::Factor, "FactorCell", "nonpositive_schur_diagonal") => {
            x.row = d.row;
            x.col = d.column;
            x.pivot = d.column;
            ("R_A04_CHOL_NOT_SPD", FactorCell, x)
        }
        (CholStageV1::Factor, "FactorCell", "pivot_guard") => {
            x.row = d.row;
            x.col = d.column;
            x.pivot = d.column;
            ("R_A04_CHOL_NEAR_PIVOT", FactorCell, x)
        }
        (CholStageV1::Factor, "FactorCell" | "FactorDotChunk", "nonfinite_arithmetic") => {
            x.row = d.row;
            x.col = d.column;
            x.pivot = d.column;
            x.term = d.term;
            (
                "R_A04_CHOL_FACTOR_NONFINITE",
                if d.phase == "FactorCell" {
                    FactorCell
                } else {
                    FactorDotChunk
                },
                x,
            )
        }
        (CholStageV1::Solve, "NormalizeChunk", r) => {
            x.row = d.row;
            x.rhs_col = d.column;
            let code = if r == "normalization_erasure" {
                "R_A04_CHOL_B_NORMALIZATION_ERASURE"
            } else {
                assert_eq!(r, "nonfinite_arithmetic");
                "R_A04_CHOL_B_NORMALIZATION_NONFINITE"
            };
            (code, NormalizeChunk, x)
        }
        (CholStageV1::Solve, phase, "nonfinite_arithmetic") => {
            x.row = d.row;
            x.rhs_col = d.column;
            x.term = d.term;
            let p = match phase {
                "ForwardRow" => ForwardRow,
                "ForwardDotChunk" => ForwardDotChunk,
                "BackwardRow" => BackwardRow,
                "BackwardDotChunk" => BackwardDotChunk,
                _ => panic!("{d:?}"),
            };
            ("R_A04_CHOL_SOLVE_NONFINITE", p, x)
        }
        (st, "ScanChunk", "nonfinite_input") => {
            x.physical_word = d.physical;
            (
                if st == CholStageV1::Factor {
                    "R_A04_CHOL_A_NONFINITE"
                } else {
                    "R_A04_CHOL_B_NONFINITE"
                },
                ScanChunk,
                x,
            )
        }
        _ => panic!("unmapped frozen numeric diagnostic {d:?} {stage:?}"),
    }
}
fn check_diag(e: &CholErrorV1, d: OracleDiag, stage: CholStageV1) {
    let (code, phase, x) = diag_expect(d, stage);
    assert_eq!(
        (
            e.code,
            e.stage,
            e.phase,
            e.operation,
            e.raw_word,
            e.mirror_raw_word,
            coords(e)
        ),
        (code, stage, phase, Some(d.op), d.raw, d.mirror, x)
    );
    assert_eq!((e.scale_so_far, e.threshold_bits), (d.scale, d.threshold));
    assert_eq!(u64::from(e.counts_prefix.polls), d.poll_actual);
}
fn check_f_error(c: &FactorCase, e: &CholErrorV1) {
    let d = c.expected.failure.unwrap();
    check_diag(e, d, CholStageV1::Factor);
    let cn = &e.counts_prefix;
    assert_eq!(count_values(cn), c.expected.counts);
    let a = &cn.arithmetic;
    let n = c.a.shape[0];
    let allocated = matches!(d.phase, "PackLowerChunk" | "FactorCell" | "FactorDotChunk");
    let p = u64::from(allocated);
    let cell = u64::from(matches!(d.phase, "FactorCell" | "FactorDotChunk"));
    let completed = u64::from(cn.factor_cells_completed);
    let col = if cell == 1 { d.column.unwrap() } else { 0 };
    let expected = [
        d.poll_actual,
        d.source_bytes.unwrap(),
        0,
        p * 8 * tri(n),
        0,
        0,
        0,
        u64::from(cn.symmetry_checks),
        completed + cell,
        completed,
        2 * u64::from(a.dot_product),
        u64::from(a.dot_add) - u64::from(d.op == "dot_add"),
        col,
        0,
        0,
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
fn check_s_error(c: &FactorCase, s: &SolveDef, e: &CholErrorV1) {
    let d = s.expected.failure.unwrap();
    check_diag(e, d, CholStageV1::Solve);
    let cn = &e.counts_prefix;
    let a = &cn.arithmetic;
    assert_eq!(count_values(cn), s.expected.counts);
    let n = c.a.shape[0];
    let p = s.b.shape[1];
    let fp = u64::from(a.forward_product);
    let bp = u64::from(a.backward_product);
    let fa = u64::from(a.forward_add) - u64::from(d.op == "forward_add");
    let ba = u64::from(a.backward_add) - u64::from(d.op == "backward_add");
    assert_eq!(u64::from(cn.staged_columns), d.staged.unwrap());
    let expected = [
        d.poll_actual,
        0,
        0,
        0,
        if d.phase == "ScanChunk" { 0 } else { 8 * n * p },
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        fp,
        bp,
        fa,
        ba,
        fp,
        bp,
        u64::from(a.forward_divide),
        u64::from(a.backward_divide),
        u64::from(cn.backward_rows_completed - cn.staged_columns),
    ];
    assert_eq!(extra_values(cn), expected);
}
fn check_admission(e: &CholErrorV1, stage: CholStageV1, code: &str, polls: u64) {
    assert_eq!(
        (
            e.stage,
            e.code,
            e.phase,
            e.operation,
            e.raw_word,
            e.mirror_raw_word,
            coords(e)
        ),
        (
            stage,
            code,
            CholPhaseV1::Admission,
            None,
            None,
            None,
            no_coords()
        )
    );
    assert_eq!((e.scale_so_far, e.threshold_bits), (None, None));
    assert!(count_values(&e.counts_prefix).is_empty());
    let mut x = [0u64; 22];
    x[0] = polls;
    assert_eq!(extra_values(&e.counts_prefix), x);
}
fn check_entry_cancel(e: &CholErrorV1, stage: CholStageV1) {
    assert_eq!(
        (
            e.stage,
            e.code,
            e.phase,
            e.operation,
            e.raw_word,
            e.mirror_raw_word,
            coords(e)
        ),
        (
            stage,
            "R_CANCELLED",
            CholPhaseV1::Entry,
            None,
            None,
            None,
            no_coords()
        )
    );
    assert_eq!((e.scale_so_far, e.threshold_bits), (None, None));
    assert!(count_values(&e.counts_prefix).is_empty());
    let mut x = [0u64; 22];
    x[0] = 1;
    assert_eq!(extra_values(&e.counts_prefix), x);
}
fn check_packed(c: &FactorCase, f: &DenseCholeskyFactorV1) {
    let e = c.expected.success.unwrap();
    let w =
        f.0.packed
            .witness()
            .iter()
            .map(|w| w.to_bits())
            .collect::<Vec<_>>();
    assert_eq!(sha_words(&w), e.packed_sha);
    if !e.packed.is_empty() {
        assert_eq!(w, e.packed);
    }
    for &(i, b) in e.packed_sample {
        assert_eq!(w[i], b);
    }
}
#[test]
fn actual_public_chol_independent_reference_corpus() {
    assert_eq!(CASES.len(), 34);
    let flag = AtomicBool::new(false);
    let (mut nf, mut bf, mut ns, mut bs) = (0, 0, 0, 0);
    for c in CASES {
        let mut bank = Bank::default();
        let a = bank.get(&c.a);
        let aq = factor_quote(&a).unwrap();
        check_f_quote(c, &aq);
        let result = factor(&a, lim(&c.quote), &flag);
        bank.check(&c.a, &a);
        let (f, r) = if c.expected.failure.is_some() {
            let e = result.expect_err("unexpected factor acceptance");
            check_f_error(c, &e);
            bf += 1;
            continue;
        } else {
            result.unwrap_or_else(|e| panic!("{} {e:?}", c.label))
        };
        nf += 1;
        check_factor(c, &f, &a, &bank);
        check_f_receipt(c, &r);
        check_packed(c, &f);
        let clone = f.clone();
        assert!(Arc::ptr_eq(&clone.0, &f.0));
        let mut previous = Vec::<(Handle, Vec<u64>)>::new();
        for (j, s) in c.solves.iter().enumerate() {
            let b = bank.get(&s.b);
            check_s_quote(c, s, &f.solve_quote(&b).unwrap());
            let result = if j.is_multiple_of(2) {
                f.solve(&b, lim(&s.quote), &flag)
            } else {
                clone.solve(&b, lim(&s.quote), &flag)
            };
            bank.check(&s.b, &b);
            check_factor(c, &f, &a, &bank);
            check_packed(c, &f);
            if s.expected.failure.is_some() {
                let e = result
                    .err()
                    .unwrap_or_else(|| panic!("unexpected solve success {} {}", c.label, s.label));
                check_s_error(c, s, &e);
                bs += 1;
            } else {
                let (x, receipt) =
                    result.unwrap_or_else(|e| panic!("{} {} {e:?}", c.label, s.label));
                let v = check_s_ok(c, s, &receipt, &x, &a, &b);
                ns += 1;
                previous.push((x, v));
            }
            for (x, v) in &previous {
                assert_eq!(lane_words(x), *v);
            }
        }
    }
    assert_eq!((nf, bf, ns, bs), (22, 12, 37, 9));
}
fn probe_match(p: CholPhaseV1, c: Coords, w: &ProbeDef) {
    assert_eq!(
        (
            format!("{p:?}"),
            CoordsDef {
                physical_word: c.physical_word,
                row: c.row,
                col: c.col,
                pivot: c.pivot,
                rhs_col: c.rhs_col,
                term: c.term
            }
        ),
        (w.phase.to_owned(), w.coords)
    );
}
#[test]
fn actual_public_chol_probe_order_caps_and_atomic() {
    let c = case_named("exact-spd-reusable-3x3");
    let mut bank = Bank::default();
    let a = bank.get(&c.a);
    let flag = AtomicBool::new(false);
    let l = lim(&c.quote);
    let (f, r) = factor(&a, l, &flag).unwrap();
    check_f_receipt(c, &r);
    for (code, short) in [
        (
            "R_A04_CHOL_BACKING_LIMIT",
            CholLimitsV1 {
                resident_bytes: l.resident_bytes - 1,
                ..l
            },
        ),
        (
            "R_A04_CHOL_WORK_LIMIT",
            CholLimitsV1 {
                work: l.work - 1,
                ..l
            },
        ),
        (
            "R_A04_CHOL_PAYLOAD_LIMIT",
            CholLimitsV1 {
                payload_bytes: l.payload_bytes - 1,
                ..l
            },
        ),
        (
            "R_A04_CHOL_BACKING_LIMIT",
            CholLimitsV1 {
                resident_bytes: 0,
                work: 0,
                payload_bytes: 0,
                response_bytes: 0,
            },
        ),
    ] {
        check_admission(
            &factor(&a, short, &flag).err().unwrap(),
            CholStageV1::Factor,
            code,
            1,
        );
        check_packed(c, &f);
    }
    for (i, want) in F_POLLS.iter().enumerate() {
        let mut seen = 0;
        let e = factor_with_probe(&a, l, &mut |p, at| {
            probe_match(p, at, &F_POLLS[seen]);
            let z = seen == i;
            seen += 1;
            z
        })
        .err()
        .unwrap();
        assert_eq!(
            (e.code, e.stage, coords(&e), e.counts_prefix.polls),
            (
                "R_CANCELLED",
                CholStageV1::Factor,
                want.coords,
                (i + 1) as u32
            )
        );
        assert_eq!(seen, i + 1);
        let (f2, r2) = factor(&a, l, &flag).unwrap();
        assert_eq!(r, r2);
        check_packed(c, &f2);
        check_packed(c, &f);
    }
    for (s, probes) in [(&c.solves[0], S1_POLLS), (&c.solves[2], S2_POLLS)] {
        let b = bank.get(&s.b);
        let sl = lim(&s.quote);
        let (prior, sr) = f.solve(&b, sl, &flag).unwrap();
        let v = check_s_ok(c, s, &sr, &prior, &a, &b);
        for (code, short) in [
            (
                "R_A04_CHOL_BACKING_LIMIT",
                CholLimitsV1 {
                    resident_bytes: sl.resident_bytes - 1,
                    ..sl
                },
            ),
            (
                "R_A04_CHOL_WORK_LIMIT",
                CholLimitsV1 {
                    work: sl.work - 1,
                    ..sl
                },
            ),
            (
                "R_A04_CHOL_PAYLOAD_LIMIT",
                CholLimitsV1 {
                    payload_bytes: sl.payload_bytes - 1,
                    ..sl
                },
            ),
        ] {
            check_admission(
                &f.solve(&b, short, &flag).err().unwrap(),
                CholStageV1::Solve,
                code,
                1,
            );
            assert_eq!(lane_words(&prior), v);
        }
        for (i, want) in probes.iter().enumerate() {
            let mut seen = 0;
            let e = f
                .solve_with_probe(&b, sl, &mut |p, at| {
                    probe_match(p, at, &probes[seen]);
                    let z = seen == i;
                    seen += 1;
                    z
                })
                .err()
                .unwrap();
            assert_eq!(
                (e.code, e.stage, coords(&e), e.counts_prefix.polls),
                (
                    "R_CANCELLED",
                    CholStageV1::Solve,
                    want.coords,
                    (i + 1) as u32
                )
            );
            assert_eq!(seen, i + 1);
            let (x, r2) = f.solve(&b, sl, &flag).unwrap();
            assert_eq!(sr, r2);
            assert_eq!(check_s_ok(c, s, &r2, &x, &a, &b), v);
            assert_eq!(lane_words(&prior), v);
            check_packed(c, &f);
        }
        bank.check(&s.b, &b);
        bank.check(&c.a, &a);
    }
}
