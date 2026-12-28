# Native dense Value bridge independent acceptance

Synthetic finite binary64 only. Uses the actual resource-context F64 owner,
shape precision, one-based column-major point indexing, zero-copy reshaping,
immutable aliasing and the native scale operation.

    cargo test --locked --offline --release --features runtime-scalable-value-experimental,runtime-foundation-experimental --test native_dense_independent_v

The test has three cases, including actual nonconstant data with a 100,003-axis
extent beyond the earlier bounded shape. The independent Python-standard-library
reference gives exact word and energy values; its 1M recipe is reference only,
not a claim that this test launches a 1M shape. Regenerate with
`python -B reference.py` and binary output redirection; compare to reference.json.
No private data or network. This gate does not assert arbitrary strided/N-D or
script-language support, performance versus MATLAB, or unbounded hardware.
