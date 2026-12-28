# Independent dynamic native DC solve V gate

The synthetic reference assembles exact rational original MNA equations in input-node and voltage-source ordinal order. It solves using independent rational elimination and checks original signed source/resistor/controlled power. No product numerical source is imported by the oracle. The actual raw binary64 solutions are scored with independent exact rational componentwise residual.

```sh
cd validation/native-dc-solve-v2
python -B math-reference.py
python -B render.py
# Compare generated table.rs to ../../tests/fixtures/native-dc-solve-v2/table.rs.
cd ../..
cargo test --locked --offline --release --features runtime-scalable-value-experimental --test native_dc_solve_independent_v -- --nocapture > actual.log
python -B validation/native-dc-solve-v2/score.py actual.log
```

15 cases: 8 admitted ordinary finite solutions, 7 exact rank/audit refusals (including singular loops and a fully floating compile-admitted network). Actual tiny-current case gives 1 V. Actual source/compiled/normalized ownership, original CSC/RHS immutable, signed power, resource accounting, foreign/wrong-job/cancel and output cleanup checks. Scope is sufficient represented-Jacobian uniqueness only, not general rank or device parity.

Exact-zero forward components use a separate derived absolute bound (not a percentage of zero): δ=128 binary64 EPS, s=|b|+|A||x*|, B=δ|A⁻¹||A|, β=||B||∞<1, L=max(δ|A⁻¹|s)/(1−β), bound_i=(δ|A⁻¹|s)_i+sum(B_i)*L. Both zero-case systems must independently satisfy exact original componentwise residual≤δ, in addition to unchanged ordinary 2e−12 residual gate and all original nonzero and power expectations. Independent exact rational bound is rounded outward only for Rust table comparison; exact scorer checks original fraction.

Optional ignored Linux-only manufactured 100003-node nonsymmetric dynamic MNA compilation and original-audit solve:
```sh
cargo test --locked --offline --release --features runtime-scalable-value-experimental --test native_dc_solve_large_v --no-run
python -B validation/native-dc-solve-v2/supervise.py PATH_TO_ACTUAL_TEST_ELF dynamic_nonsymmetric_dc_100003
```
Separate finite child AS1843MiB, logical numeric1GiB/work4B/payload64MiB, actual host memory before launch. No default large CI. This is a specific grounded band/controlled-source network, not arbitrary circuit convergence.
