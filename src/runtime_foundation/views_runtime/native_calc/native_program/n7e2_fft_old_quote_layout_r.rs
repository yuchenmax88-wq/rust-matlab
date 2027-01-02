//! Prior ControlQuote layout actual surrogate, no changed prior field shape.
//! Child structured.rs.
use super::*;
use std::mem::{align_of, size_of};
#[allow(dead_code)]
struct PriorControlQuote {
    work: u128,
    resident: u128,
    owners: u128,
    two_sources: bool,
    lu_factors: usize,
    lu_solves: usize,
    lu_reservations: u32,
    dense_factors: DenseOpCount,
    dense_solves: DenseOpCount,
    chol_factors: DenseOpCount,
    chol_solves: DenseOpCount,
    qr_factors: DenseOpCount,
    qr_solves: DenseOpCount,
    qr_solution_calls: DenseOpCount,
    qr_residual_calls: DenseOpCount,
}
#[test]
fn n7e2_r_old_control_quote_layout_unchanged() {
    assert_eq!(size_of::<ControlQuote>(), size_of::<PriorControlQuote>());
    assert_eq!(align_of::<ControlQuote>(), align_of::<PriorControlQuote>());
    assert!(size_of::<OwnerAnalysis>() <= 512);
}
