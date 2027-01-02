//! Independent actual rectangular quote phase role proof. Child qr_v1.rs.
//! The old retained Stats/Result/prefix/context envelope is unchanged.
use super::*;
#[test]
fn n7d4a_r_actual_rect_stats_live_phase_max_within_old_role() {
    use std::mem::size_of as z;
    // Scalar scope: m,n,d,down,a,b; s1/s2; at most four operands
    // in one checked-polynomial expression, plus actual scalar sums and
    // returned (q,v,t,u,di), both five u64.
    let scalar = (6 + 2 + 4) * z::<u128>() + z::<[u64; 5]>() + z::<(u64, u64, u64, u64, u64)>();
    // Prefix scope: m,down,a,b + cm,jm,ca,ja,c_h,c_t; inside
    // actual chunk_prefix x,q,r,tri,cube,c,j and three checked
    // expression operands, with narrowed q,v,t,u,di retained.
    let prefix = (10 + 7 + 3) * z::<u128>() + z::<(u64, u64, u64, u64, u64)>();
    assert_eq!(
        (
            QR_RECT_STATS_SCALAR_ROLE,
            QR_RECT_STATS_PREFIX_ROLE,
            QR_RECT_STATS_LOCAL_ROLE
        ),
        (scalar, prefix, scalar.max(prefix))
    );
    let old = 25 * z::<u128>();
    assert!(scalar.max(prefix) <= old);
    assert_eq!(
        QR_QUOTE_STATS_ROLE,
        z::<Stats>()
            + z::<R<Stats, u64>>()
            + old
            + z::<Option<(u128, u128)>>()
            + z::<&Context<u64>>()
    );
    // All existing explicit rank digest labels/codes are immutable; new
    // full-row code appended, not a repurposed column/threshold code.
    assert_eq!(
        [
            QrRankReasonV2::FullColumnRank.code(),
            QrRankReasonV2::Threshold.code(),
            QrRankReasonV2::ZeroScale.code(),
            QrRankReasonV2::FullRowRank.code()
        ],
        [0, 1, 2, 3]
    );
    assert_eq!(
        [
            QrRankReasonV2::FullColumnRank.label(),
            QrRankReasonV2::Threshold.label(),
            QrRankReasonV2::ZeroScale.label(),
            QrRankReasonV2::FullRowRank.label()
        ],
        [
            "full-column-rank",
            "threshold",
            "zero-scale",
            "full-row-rank"
        ]
    );
}
