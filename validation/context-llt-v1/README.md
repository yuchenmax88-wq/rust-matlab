# Independent context sparse LLT acceptance

34 synthetic canonical cases across compact/wide widths and one distinct-owner
repeat (69 factor attempts). The mathematical reference renews the exact
Fraction/binary64 arithmetic on independent public synthetic seed matrices and
uses a separate clique graph oracle. The resulting fixture has no legacy
executable, old resource tariff, or old binary output requirement. Rational
normalization/reconstruction scoring checks actual factor words and independently
recomputes actual digest; ordinary relative error is not promised for
underflow/cancellation.

    cargo test --locked --offline --release --features runtime-scalable-value-experimental --test context_llt_independent_v -- --nocapture

Capture stdout from that actual test executable/build in a file and run
`python -B validation/context-llt-v1/score.py ACTUAL_LOG` for independent exact
rational reconstruction and factor-digest verification of the 35 successful
cases.

The separate ignored scale integration target context_llt_large_v is for
supervised execution only. Build it with --no-run, then on Linux use
supervise.py with the actual printed test executable and filter
actual_context_llt_diag_100001, actual_context_llt_diag_1m,
actual_context_llt_diag_10m, or actual_context_llt_band_100003.
The child has explicit finite numeric/work/address-space budgets, and wall/RSS
are reported separately from logical capacity. Diagonal evidence is not a
claim that arbitrary 10M sparse fill or a general linear solve is supported.

The pure public seed support is used solely to regenerate synthetic arithmetic
truth; the new fixture retains only mathematical outputs/refusal and versioned
context hashes, not old pricing. Regenerate reference.json with reference.py
and large-reference.json with large-reference.py using binary stdout. Render
with prepare-table.py / prepare-large.py (canonical LF) to tests/fixtures/context-sparse-llt-v1 and
compare byte-for-byte. No user data or network.
