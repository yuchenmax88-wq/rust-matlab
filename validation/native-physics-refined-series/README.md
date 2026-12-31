# Independent live refined series verification

Actual synthetic native CLI producer recordings for the numerical reference were
collected on the native refined-observation stage (published parent 9d2f9ca)
under the exact same deck, budget and selection. The frozen JSON contains the
expected canonical projection bytes, raw source hashes and independent selected
values. The independent scorer runs the actual native producer and the actual
live selected-series caller separately, validates real raw numerical/physical
evidence using the sibling producer oracle, then compares the new projected
wire, actual counts and genuine lower/consumer refusal prefixes. No
successful output is fabricated. Only synthetic engineering inputs are used.

Run on an existing release binary:

```sh
python -B validation/native-physics-refined-series/verify_series.py target/release/ruat \
  --validation validation/native-physics-refined --logs /tmp/ruat-live-refined-proof --scale range
```

The original reference uses the existing sibling fixtures/generator, not
duplicated large recordings. The optional `--disabled-cli` points to a real
no-default-feature executable. Use `--scale none` for only the small cases.
