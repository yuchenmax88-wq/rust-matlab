# Independent native GMRES V gate

Regenerate independently rational synthetic matrices and exact manufactured RHS in this directory:

```sh
python -B math-reference.py
python -B render.py
```

Compare generated table.rs with ../../tests/fixtures/native-gmres-v1/table.rs, then remove the local copy. Verify actual output (no engine reference imports):

```sh
cargo test --locked --offline --release --features runtime-scalable-value-experimental --test native_gmres_independent_v -- --nocapture > actual.log
python -B validation/native-gmres-v1/score.py actual.log
```

14 synthetic systems with rational residual truth: 11 expected successes and 3 correct no-convergence/breakdown/pivot refusals, including nonsymmetric, indefinite, restarted, singular-consistent, zero RHS and power-of-two scale controls. Separate actual policy, cancellation, exact work/resident one-short checks. Verify true mathematical residual, not an internal estimate; no arbitrary convergence or general forward error claim.

Optional ignored large supervised tests (Linux only; no default CI):
```sh
cargo test --locked --offline --release --features runtime-scalable-value-experimental --test native_gmres_large_v --no-run
python -B validation/native-gmres-v1/supervise.py PATH_TO_ACTUAL_TEST_ELF gmres_band_100003
python -B validation/native-gmres-v1/supervise.py PATH_TO_ACTUAL_TEST_ELF gmres_diagonal_1m
python -B validation/native-gmres-v1/supervise.py PATH_TO_ACTUAL_TEST_ELF gmres_diagonal_10m
```

Each child has finite 1 GiB logical numeric budget, 2B credits and 1843 MiB address-space limit; actual host memory observed before each. The large tests use manufactured exact dyadic RHS and an independent row residual; the diagonal case is scale evidence, not general Krylov convergence.
