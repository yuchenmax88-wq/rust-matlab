# Independent dynamic native linear-DC equation compiler V gate

This is an equation compilation gate only: no rank certificate, solution, or claim of complete electrical device support. Source synthetic records are native tracked U64/F64 and retained by borrow. Independent exact rational MNA reference generates the sorted canonical CSC and RHS. The frozen RHS contract is IEEE unary negation of represented F(0): independently derive signed zero from initial +0, primitive device contributions, and original source record order; preserve all nonzero mathematical words and canonical CSC zero-elision.

Regenerate in this directory with `python -B reference.py`, compare generated table.rs with ../../tests/fixtures/native-dc-compile-v2/table.rs.

```sh
cargo test --locked --offline --release --features runtime-scalable-value-experimental --test native_dc_compile_independent_v -- --nocapture
```

Nine actual fixtures (47 CSC words,29 RHS words,67 actual Jacobian term calls), source identity/retention, exact metadata, real zero Jacobian and singular voltage loops admitted as equations, 11 invalid source topology/range cases and actual entry cancellation.

Optional ignored Linux supervised 100003-node generic band equation compilation when host resources safely permit:

```sh
python -B validation/native-dc-compile-v2/supervise.py PATH_TO_ACTUAL_TEST_ELF actual_dynamic_band_100003
```

Explicit child AS768MiB, numeric256MiB, work2B, actual observed physical memory and no default CI large run. This case checks actual all canonical structure/value/RHS words; it is not a solver benchmark.
