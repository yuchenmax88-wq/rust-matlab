//! Independent small-shape explicit loops and long O(1) checked quote comparisons. Child qr_v1.rs.
use super::*;
fn k(x: u64) -> u64 {
    x.div_ceil(256)
}
fn ch(x: u64) -> u64 {
    (1..=x).map(k).sum()
}
fn t(d: u64, r: u64) -> u64 {
    r * (d - r) + r * r.saturating_sub(1) / 2
}
fn h(b: u64) -> u64 {
    b + 64 * (b + 9).div_ceil(64)
}
fn independent(m: u64, n: u64, r: u64, p: u64, b: u64) -> (u64, u64) {
    let u = r * r.saturating_sub(1) / 2;
    let j = |d| ch(d) - ch(d - r);
    let poll = 8
        + k(b)
        + p * (k(m)
            + r
            + 2 * j(m)
            + 2 * k(m - r)
            + 1
            + k(n)
            + k(r)
            + r
            + ch(r.saturating_sub(1))
            + r
            + 2 * j(n)
            + if r > 0 { 2 * k(n) } else { 0 });
    let work = b
        + 5 * m * p
        + 8 * m * p
        + r * p
        + p * (6 * r + 9 * t(m, r))
        + p * (8 * (m - r) + 4)
        + 5 * p
        + n * p
        + 8 * r * p
        + 4 * u * p
        + 5 * r * p
        + r * p
        + p * (6 * r + 9 * t(n, r))
        + if r > 0 { 7 * n * p } else { 0 };
    (work + n * p + p + 1536 + 64 * n + 64 + poll, poll)
}
#[test]
fn n7d3a_r_actual_cod_quote_exact_and_legacy_count_abi() {
    use std::mem::{align_of as a, size_of as z};
    assert_eq!((z::<QrArithmeticCountsV1>(), z::<QrCountsV1>()), (88, 232));
    assert_eq!(
        (z::<QrArithmeticCountsV1<u64>>(), z::<QrWideCountsV1>()),
        (176, 464)
    );
    assert_eq!((a::<QrCountsV1>(), a::<QrWideCountsV1>()), (4, 8));
    let c = Context::<u64>::new(QrStageV1::Factor);
    for (m, n, r, p) in [
        (1, 1, 1, 1),
        (4, 3, 2, 2),
        (257, 257, 256, 2),
        (513, 257, 3, 1),
        (100000, 3, 2, 2),
        (4096, 4096, 4096, 4),
    ] {
        let original = factor_price(&c, n, r, m * n).unwrap();
        let q = factor_cod_price(&c, n, r, m * n).unwrap();
        assert_eq!(q.source_hash_bytes, 107 + 8 * n * r);
        assert_eq!(
            q.work,
            original.work - h(35 + 8 * n * r) + h(107 + 8 * n * r) + 64
        );
        assert_eq!(q.poll, original.poll);
        assert_eq!(q.source_retained_full_bytes, 8 * m * n);
        assert_eq!(
            (q.packed_bytes, q.tau_bytes, q.permutation_bytes),
            (8 * n * r, 8 * r, 8 * r)
        );
        assert_eq!(q.factor_hash_bytes, 84 + 8 * n * r + 16 * r);
        for r in [0, r] {
            for shared in [false, true] {
                let b = if shared { m * n } else { m * p };
                if shared && p != n {
                    continue;
                }
                let q = solve_cod_price(&c, [m, n, r, p], [m * n, b], shared).unwrap();
                let (w, polls) = independent(m, n, r, p, b);
                assert_eq!((q.work, q.poll), (w, polls));
                assert_eq!(
                    (q.scratch_bytes, q.output_bytes, q.residual_bytes),
                    (8 * m, 8 * n * p, 8 * p)
                );
                assert_eq!(
                    q.resident_bytes,
                    8 * (m * n
                        + m * n
                        + 2 * n
                        + n * r
                        + 2 * r
                        + if shared { 0 } else { b }
                        + m
                        + n * p
                        + p)
                );
            }
        }
    }
    assert!(factor_cod_price(&c, u64::MAX, u64::MAX, u64::MAX).is_err());
    assert!(solve_cod_price(&c, [u64::MAX, 1, 1, u64::MAX], [u64::MAX, u64::MAX], false).is_err());
    assert_eq!(factor_cod_price(&c, 3, 2, 12).unwrap().work, 2800);
    assert_eq!(
        solve_cod_price(&c, [4, 3, 2, 2], [12, 8], false)
            .unwrap()
            .work,
        2325
    );
    assert_eq!(
        solve_cod_price(&c, [4, 3, 0, 2], [12, 8], false)
            .unwrap()
            .work,
        2019
    );
}
