# Independent native GEMM V gate

The exact rational Python reference rounds each product and sum independently to binary64 in ascending K, including signed-zero results, min-subnormal underflow, overflow, non-fused arithmetic and tile boundaries. It generates synthetic case data and an exact Rust table. Regenerate in this directory using `python -B reference.py`, compare table.rs with ../../tests/fixtures/native-gemm-v1/table.rs, then remove the local generated table.

```sh
cargo test --locked --offline --release --features runtime-scalable-value-experimental --test native_gemm_independent_v -- --nocapture
```

Checks 19 independent small cases with 6334 successful value words and 3 first-nonfinite output refusals, true 100003×3 × 3×2 rectangular computation with all 200006 output words checked, shared/foreign owner identity, actual capacity accounting, exact admitted work and known one-short cap refusal before scans. No MATLAB speed or complete feature parity claims.
