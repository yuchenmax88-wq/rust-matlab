//! Independent explicit old CPQR sum vs widened constant-time quote.
use super::*;
#[test]
fn n7d1_r_exact_qr_stats_and_legacy_abi() {
    use std::mem::{align_of as a, size_of as z};
    assert_eq!((z::<QrArithmeticCountsV1>(), z::<QrCountsV1>()), (88, 232));
    assert_eq!(
        (z::<QrArithmeticCountsV1<u64>>(), z::<QrWideCountsV1>()),
        (176, 464)
    );
    assert_eq!((a::<QrCountsV1>(), a::<QrWideCountsV1>()), (4, 8));
    let old = Context::<u32>::new(QrStageV1::Factor);
    let wide = Context::<u64>::new(QrStageV1::Factor);
    for (m, n) in [
        (1, 1),
        (2, 1),
        (3, 2),
        (255, 1),
        (255, 255),
        (256, 255),
        (256, 256),
        (257, 256),
        (257, 257),
        (512, 257),
        (512, 512),
        (513, 512),
        (513, 513),
        (1024, 1024),
        (100000, 3),
        (4096, 4096),
    ] {
        let mut b = [0u128; 10];
        for k in 0..n {
            let h = u128::from(m - k);
            let t = h - 1;
            let nc = u128::from(n - k);
            let s = nc - 1;
            let c = |x: u128| x.div_ceil(256);
            let v = [
                nc,
                h * nc,
                t,
                s,
                t * s,
                nc * c(h),
                c(h),
                c(t),
                s * c(h),
                c(s),
            ];
            for i in 0..10 {
                b[i] += v[i];
            }
        }
        let x = stats(&wide, m, n).unwrap();
        assert_eq!(
            [x.q, x.v, x.t, x.u, x.d, x.cc_h, x.c_h, x.c_t, x.sc_h, x.c_s].map(u128::from),
            b,
            "{m}x{n}"
        );
        let f = factor_price(&wide, m, n, m * n).unwrap();
        assert_eq!(f, factor_price(&old, m, n, m * n).unwrap());
        let s = solve_price(&wide, [m, n, 3], [m * n, m * 3], false).unwrap();
        assert_eq!(
            s,
            solve_price(&old, [m, n, 3], [m * n, m * 3], false).unwrap()
        );
        if m == 4096 {
            assert!(f.candidate_norm > u64::from(u32::MAX));
        } // quote only, no giant arithmetic claim
    }
    assert!(stats(&wide, 0, 0).is_err());
    // The shared grouped helper is now rectangular; strict public pricing
    // still refuses wide matrices. Two real pivot rows, three then two
    // candidate columns, one reflector tail word, three trailing applications.
    let x = stats(&wide, 2, 3).unwrap();
    assert_eq!(
        [x.q, x.v, x.t, x.u, x.d, x.cc_h, x.c_h, x.c_t, x.sc_h, x.c_s],
        [5, 8, 1, 3, 2, 5, 2, 1, 3, 1]
    );
    assert!(factor_price(&wide, 2, 3, 6).is_err());
    assert!(factor_price(&old, 2, 3, 6).is_err());
    assert!(solve_price(&wide, [2, 3, 1], [6, 2], false).is_err());
    assert!(solve_price(&old, [2, 3, 1], [6, 2], false).is_err());
    assert!(stats(&wide, u64::MAX, u64::MAX).is_err());
    let mut c = Context::<u64>::new(QrStageV1::Solve);
    c.counts.polls = u64::from(u32::MAX);
    c.poll(QrPhaseV1::Entry, Coords::default(), &mut |_, _| false)
        .unwrap();
    assert_eq!(c.counts.polls, u64::from(u32::MAX) + 1);
}
// Append to private matrix/qr_v1.rs child n7d1_qr_quote_r.rs.
#[test]
fn n7d1_r_actual_qr_nested_math_role() {
    use std::mem::size_of as z;
    assert_eq!(
        QR_TRAVERSE_NESTED_ROLE,
        z::<NormSite>()
            + z::<ApplySite>()
            + 2 * z::<&[f64]>()
            + z::<&mut [f64]>()
            + z::<&mut Context<u64>>()
            + z::<&mut &std::sync::atomic::AtomicBool>()
            + z::<Result<f64, QrWideErrorV1>>()
            + 5 * z::<usize>()
            + 5 * z::<f64>()
    );
}

#[test]
fn n7d1_r_actual_qr_grouped_prefix_role() {
    use std::mem::size_of as z;
    // Preserve the original reserved envelope. The new actual rectangular
    // scalar/prefix phase maxima are checked independently by the N7d4a role test.
    assert_eq!(
        QR_QUOTE_STATS_ROLE,
        z::<Stats>()
            + z::<Result<Stats, QrWideErrorV1>>()
            + 25 * z::<u128>()
            + z::<Option<(u128, u128)>>()
            + z::<&Context<u64>>()
    );
}
