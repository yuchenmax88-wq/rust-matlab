# Native context sparse symbolic acceptance

This is an independent graph-clique elimination oracle using only synthetic
canonical sparse patterns. Small tests verify both compact and wide index
layouts, general permutations, fill and update counts, pattern and plan hashes,
raw factor/row-incidence arrays, source owner lifetime and actual ledger data.

    cargo test --locked --offline --release --features runtime-scalable-value-experimental --test context_symbolic_v

The separate context_symbolic_large_v test target contains ignored supervised
scale tests. Do not enable them in default CI. On Linux, build that target with
--no-run, locate the actual test executable printed by Cargo, then run
supervise.py with its executable path and one exact test filter
(actual_context_symbolic_diag_100001, actual_context_symbolic_diag_1m, or
actual_context_symbolic_diag_10m). The supervisor requires observed host memory
headroom, caps that child address space, and reports actual RSS and wall time
separately from logical ledger capacity. The analyzer validates a real native
CSC diagonal pattern; it does not run numerical factorization or dense
materialization.

Independent reference regeneration:

    python -B context-symbolic-reference.py > context-symbolic-reference.check.json
    python -B prepare-table.py < context-symbolic-reference.json > small.check.rs
    python -B prepare-large-table.py < context-symbolic-reference.json > large.check.rs

Use binary stdout redirection (e.g. subprocess files opened wb) where shells
alter encodings. Renderers emit canonical LF. Compare with the committed fixture
files in tests/fixtures/context-symbolic-v1/ byte-for-byte. No private data, network, or legacy artifact required.
