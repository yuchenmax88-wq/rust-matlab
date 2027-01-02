//! Child qr_v1.rs, actual nested quote terms.
use super::*;
#[test]
fn n7d3a_r_actual_cod_nested_quote_role() {
    use std::mem::size_of as z;
    let common = z::<CodSolveQuoteV1>()
        + z::<R<CodSolveQuoteV1, u64>>()
        + z::<[u64; 4]>()
        + z::<[u64; 2]>()
        + z::<bool>()
        + z::<&Context<u64>>();
    let nested_stats = QR_QUOTE_STATS_ROLE + z::<Stats>() + 12 * z::<u64>();
    let sums = 30 * z::<u64>() + z::<[u64; 21]>();
    assert_eq!(COD_SOLVE_QUOTE_ROLE, common + nested_stats.max(sums));
}
