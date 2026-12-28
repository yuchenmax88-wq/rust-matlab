# Independent parsed native DC resource gate

Public synthetic adapter dc1_resource_r.rs is registered in the shared
resource ledger. Run:
    cargo test --locked --offline --release --lib --features runtime-scalable-value-experimental dc1_resource_public -- --nocapture --test-threads=1

Independent actual release: 6 tests passed, including 20 resource boundaries,
8 cancel/retry checks, actual allocation/
pressure boundaries, physical precommit audit rejection, cancel/retry,
exact stage credits, physical output/owner lifecycle, rank and scope refusal.
The independent rational/accounting oracle.py and expected.json are public
synthetic originals; regenerate with python -B oracle.py.
The solver native ledger is genuine; the bounded legacy model/assembly
host heap remains outside that ledger. No general MNA or large-scale claim.
Complete proof SHA256:
d8a2a8b718a4c71ad8952ad1ed7dc31f256c24826d798b6df2a88f5567e8c2a6.
