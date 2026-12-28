# Independent native linear-DC original physical audit

Generate exact rational circuit matrices and solutions with `python -B reference.py` in this directory; compare generated table.rs with ../../tests/fixtures/native-dc-v1/table.rs. Actual numerical proof:

```sh
cargo test --locked --offline --release --features runtime-scalable-value-experimental --test native_dc_independent_v -- --nocapture > actual.log
python -B validation/native-dc-v1/score.py actual.log
```

14 independent synthetic tests (8 positive and 6 physically invalid/unproved/audit-rejected); tiny 1e-15 A/S -> 1V, signed current/ideal voltage constraints, floating voltage source with grounded network, nonsymmetric ±controlled current sources, original KCL and signed resistor/controlled/independent-source power. Exact Fraction residual oracle. The lone fully unanchored floating pair refuses at incumbent parser P_FLOATING before invoking V1 native solve; other five actual Rank/Audit refusal controls exercise native path. This is not exhaustive MNA, all devices or arbitrary rank inference. Unsupported/cancellation and genuine output owner cleanup also checked.
