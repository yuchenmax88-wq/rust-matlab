//! Independent O(1) ranked tariff differences and strict ABI.
use super::*;
#[test]
fn n7d2_r_actual_ranked_quotes_checked_and_strict_layout() {
    use std::mem::{align_of as a, size_of as z};
    assert_eq!((z::<QrArithmeticCountsV1>(), z::<QrCountsV1>()), (88, 232));
    assert_eq!(
        (z::<QrArithmeticCountsV1<u64>>(), z::<QrWideCountsV1>()),
        (176, 464)
    );
    assert_eq!((a::<QrCountsV1>(), a::<QrWideCountsV1>()), (4, 8));
    let c = Context::<u64>::new(QrStageV1::Factor);
    let h = |b: u64| b + 64 * (b + 9).div_ceil(64);
    for (m, n, p) in [
        (1, 1, 1),
        (3, 2, 2),
        (4, 3, 2),
        (257, 257, 1),
        (513, 257, 3),
        (100000, 3, 2),
        (4096, 4096, 4),
    ] {
        let f = factor_price(&c, m, n, m * n).unwrap();
        let r = factor_ranked_price(&c, m, n, m * n).unwrap();
        assert_eq!(r.factor_hash_bytes, 125 + 8 * m * n + 16 * n);
        assert_eq!(r.factor_hash_blocks, (r.factor_hash_bytes + 9).div_ceil(64));
        assert_eq!(
            r.work,
            f.work - h(f.factor_hash_bytes) + h(r.factor_hash_bytes) + n + n.div_ceil(256) + 64
        );
        assert_eq!(r.poll, f.poll + n.div_ceil(256));
        assert_eq!(
            (
                r.packed_bytes,
                r.tau_bytes,
                r.permutation_bytes,
                r.resident_bytes
            ),
            (
                f.packed_bytes,
                f.tau_bytes,
                f.permutation_bytes,
                f.resident_bytes
            )
        );
        let f = solve_price(&c, [m, n, p], [m * n, m * p], false).unwrap();
        let r = solve_ranked_price(&c, [m, n, p], [m * n, m * p], false).unwrap();
        assert_eq!(r.work, f.work + 8 * n * p + 2 * p * n.div_ceil(256));
        assert_eq!(r.poll, f.poll + 2 * p * n.div_ceil(256));
        assert_eq!(
            (
                r.scratch_bytes,
                r.output_bytes,
                r.residual_bytes,
                r.resident_bytes
            ),
            (
                f.scratch_bytes,
                f.output_bytes,
                f.residual_bytes,
                f.resident_bytes
            )
        );
    }
    assert!(factor_ranked_price(&c, u64::MAX, u64::MAX, u64::MAX).is_err());
    assert!(solve_ranked_price(&c, [u64::MAX, 1, u64::MAX], [u64::MAX, u64::MAX], false).is_err());
    assert_eq!(factor_ranked_price(&c, 3, 2, 6).unwrap().work, 2766);
    assert_eq!(factor_ranked_price(&c, 4, 3, 12).unwrap().work, 3476);
    assert_eq!(
        factor_ranked_price(&c, 257, 257, 66049).unwrap().work,
        100882460
    );
}
