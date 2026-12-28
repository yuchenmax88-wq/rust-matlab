# Independent native context LLT multi-RHS solve

Synthetic canonical native RHS, exact original coordinate reconstruction and
separately generated rational/binary64 reference. The small test covers
24 cases across both index widths, actual factor reuse, source-owner RHS
alias, host NativeDense bridge, exact ingress/caps/authority, and arithmetic
refusals.

    cargo test --locked --offline --release --features runtime-scalable-value-experimental,runtime-sparse-llt-solve-experimental --test context_llt_solve_independent_v -- --nocapture

Capture the real test log, then run
`python -B validation/context-llt-solve-v1/score.py ACTUAL_LOG` to independently
score all 22 successful raw solution vectors and original-coordinate residual
and energy. The retained seed support only regenerates mathematical truth; no
old executable or resource tariff is part of the current gate.

The separate ignored context_llt_solve_large_v test target runs actual complete
source construction, symbolic analysis, factor, and one or multiple RHS.
Use Linux supervise.py with the actual test executable built --no-run and one
exact filter: actual_context_llt_solve_diag_100001,
actual_context_llt_solve_diag_1m, actual_context_llt_solve_band_100003,
actual_context_llt_solve_diag_10m. It enforces a finite logical budget and child
AS guard; current observed host headroom must suffice. Do not run default CI
large tests. RSS/time are actual child observations, distinct from logical
budget. Diagonal exact output residual/energy and real band reconstruction
are verified, not an arbitrary dense/indefinite/fill-heavy claim.

Regenerate reference.json and large-reference.json with reference.py and
prepare-large.py, then render small/large table via prepare-table.py / render-large.py.
Use binary stdout for byte-exact fixture regeneration. All synthetic public
sources, no user data/network.
