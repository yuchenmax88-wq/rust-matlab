# Experimental sparse corrections (private candidate)

```text
ruat physics --backend sparse-experimental FILE [NEW_OUTPUT_DIR]
```

This opt-in uses the same ruat-physics 2 device laws, step/event schedule, Newton loop and physical audit as `ruat physics FILE`. The sparse choice does not invoke the dense linear solve or its rank diagnostic. The Rust alternative is `Physics::simulate_sparse_experimental()`. Legacy formats are refused; the default CLI, `simulate()`, and their result format are unchanged. The host-side CLI input and result publication rules still apply. A successful run is **unchecked** (exit 3), not validated against reference data just because it converges. A failed run exits 2 with the standard error JSON and no new result directory.

The explicit result adds `linear_backend`. Counters apply to this simulation only:

- `stamp_slots_peak`: maximum distinct touched coordinates of one Jacobian (includes cancellations); `jacobian_nnz_peak`: maximum surviving nonzero entries of a completed assembly. `factor_slots_peak` counts factor entries, including retained multipliers. None are process memory in bytes.
- `corrections` counts linear calls; `row_swaps` counts numerical pivot exchanges, not the structural reordering. `linear_work` counts charged linear solver operations; `charged_work` adds normalization/reordering allowance. These counts are neither timing nor all CPU work. The receipt includes separate stamp, per-factor slots, per-correction and run work limits.
- `max_normalized_original_row_backward_error` is the maximum floating evaluation of |Ax−b|/(|A||x|+|b|) by row for the original linear correction system after row normalization, not the physical residual, forward error, or proof of rank. The widened arithmetic route also verifies its acceptance inequality with exact dyadic arithmetic. `max_condition_proxy` is a factor-growth-based screen, not a certified condition number.
- Only exact zero/repeated/opposite rows in the assembled affine equations can supply the new diagnostic witnesses. A dependent pair does not establish global consistency. Other bad pivots can be refused as rank-or-scale unresolved. No diagonal shunts, rank guessing, or dense fallback.

Ordinary model limits (32 nodes, 96 authored components, dense cubic admission screen) remain in force. Within that envelope additional limits govern sparse work. Out-of-range coefficients or corrections are refused, including some representable systems. No claim about arbitrary network size, performance superiority or Windows validation.

Reproduce with `cargo test --locked --offline --test v10_sparse_experimental_cli` and `cargo run --locked --offline --example quality -- --full --no-bench`. The synthetic M1/M2 and deep BJT fixtures are under `validation/fixtures/`. No dependencies or external measurements are added.

A distinct [ordered sparse experiment](SPARSE_ORDERED_EXPERIMENTAL.md) has a different charged-work contract. Selecting this original backend never enables it.
