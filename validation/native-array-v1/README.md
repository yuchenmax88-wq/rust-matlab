# Independent native N-D affine view gate

Regenerate synthetic reference coordinates via `python -B reference.py` in this directory; compare generated table.rs with ../../tests/fixtures/native-array-v1/table.rs.

```sh
cargo test --locked --offline --release --features runtime-scalable-value-experimental --test native_array_independent_v -- --nocapture
```

Independent coordinate Cartesian enumeration (first axis fastest), 13 cases, 35 affine states and 454 raw words plus explicit materialization of each; rank-zero, rank-eight, zero extents, negative stride/permutation, singleton broadcast, canonical reshape, signed zero/subnormal preservation and actual owner retention. True 400012-word rank-3 large affine composition and materialization. Separate genuine cap/authority/layout failure gates. No product source used to derive numerical reference; no arbitrary language or platform claims.
