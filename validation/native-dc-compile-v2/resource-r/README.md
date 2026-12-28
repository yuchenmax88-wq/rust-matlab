# Independent D1 native resource gate

Synthetic public reference: reference.py + reference.json and renderer
render.py. The generated exact Rust fixture is registered in the native
compiler module with d1_resource_r.rs/d1-cases.rs. These originals are
copied unchanged from their independently completed proof.

Run:
    cargo test --locked --offline --release --lib --features runtime-scalable-value-experimental d1_resource_public -- --nocapture --test-threads=1

Independent actual release result: 6 tests passed, including 300 actual
cancellation cuts, actual grouped prospective and returned capacity refusals,
zero-byte native owners, work floors, source authority, exact published
physical pointers and atomic four-owner lifecycle. No solve or rank claim.
Complete proof SHA256:
a5454003136cf1b05dffb33b2f1fc1815a65755d9d528dda2aec850b7c09d642.
