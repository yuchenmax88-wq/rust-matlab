//! Checked closed-form quote and retained original narrow ABI, one shared generic lane.
use super::*;
#[test]
fn n7c1_r_exact_chol_stats_closed_form_and_old_abi() {
    use std::mem::{align_of, size_of};
    assert_eq!(
        (
            size_of::<CholArithmeticCountsV1>(),
            size_of::<CholCountsV1>()
        ),
        (60, 200)
    );
    assert_eq!(
        (
            size_of::<CholArithmeticCountsV1<u64>>(),
            size_of::<CholWideCountsV1>()
        ),
        (120, 400)
    );
    assert_eq!(
        (align_of::<CholCountsV1>(), align_of::<CholWideCountsV1>()),
        (4, 8)
    );
    let narrow = Context::<u32>::new(CholStageV1::Factor);
    let wide = Context::<u64>::new(CholStageV1::Factor);
    let chunk = |x: u128| x.div_ceil(256);
    for n in [1u64, 2, 255, 256, 257, 512, 513, 1024, 1025, 4096] {
        let nn = u128::from(n);
        let mut p = 0;
        let mut f = 0;
        let mut row = 0;
        for j in 0..nn {
            p += chunk(nn - j);
            f += (nn - j) * chunk(j);
            row += chunk(j);
        }
        let q = (nn - 1) / 256;
        let r = (nn - 1) % 256;
        let row_formula = 256 * q * (q + 1) / 2 + r * (q + 1);
        let weight = if q == 0 {
            0
        } else {
            65536 * q * (q + 1) * (q - 1) / 3
        } + 32896 * q * (q + 1) / 2
            + (q + 1) * (256 * q * r + r * (r + 1) / 2);
        assert_eq!(
            (p, f, row),
            (
                row_formula + chunk(nn),
                nn * row_formula - weight,
                row_formula
            )
        );
        let s = stats(&wide, n).unwrap();
        assert_eq!(
            (
                u128::from(s.pack_chunks),
                u128::from(s.factor_dot_chunks),
                u128::from(s.row_dot_chunks)
            ),
            (p, f, row)
        );
        let old = factor_price(&narrow, n, n * n).unwrap();
        let new = factor_price(&wide, n, n * n).unwrap();
        assert_eq!(old, new);
        assert_eq!(
            u128::from(new.poll),
            8 + chunk(nn * nn) + nn * chunk(nn) + 2 * p + nn * (nn + 1) / 2 + f
        );
        let old = solve_price(&narrow, n, 3, n * n, 3 * n, false).unwrap();
        let new = solve_price(&wide, n, 3, n * n, 3 * n, false).unwrap();
        assert_eq!(old, new);
        assert_eq!(
            u128::from(new.poll),
            6 + chunk(3 * nn) + 3 * (chunk(nn) + 2 * nn + 2 * row)
        );
    }
    assert!(stats(&wide, 0).is_err());
    assert!(stats(&wide, u64::MAX).is_err());
    let q = factor_price(&wide, 4096, 4096 * 4096).unwrap();
    assert!(q.factor_dot_arithmetic / 4 > u64::from(u32::MAX)); // quote only, no giant arithmetic claim
    let mut c = Context::<u64>::new(CholStageV1::Factor);
    c.counts.polls = u64::from(u32::MAX);
    c.poll(CholPhaseV1::Entry, Coords::default(), &mut |_, _| false)
        .unwrap();
    assert_eq!(c.counts.polls, u64::from(u32::MAX) + 1);
}
// Append to n7c1_chol_counter_quote_boundary_r.rs (child of matrix/chol_v1).
#[test]
fn n7c1_r_actual_grouped_quote_role() {
    use std::mem::size_of as sz;
    // q,r,tri,cubic,row,weighted,factor; n,l,down,up,s,t,d.
    assert_eq!(
        CHOL_QUOTE_STATS_ROLE,
        sz::<Stats>()
            + 7 * sz::<u128>()
            + 7 * sz::<u64>()
            + sz::<Result<Stats, CholWideErrorV1>>()
            + sz::<&Context<u64>>()
    );
}
