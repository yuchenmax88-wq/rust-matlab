# Independent exchange validation

Run the source-only adapters as a separate opt-in gate on Linux (Rust 1.100.1 and Python 3). Prime the cargo cache using each adapter's checked-in lockfile if necessary; the gate itself requires offline builds. This never adds a dependency to the RUAT calculation crate.

```sh
bash exchange/check-offline.sh /absolute/new-evidence-directory
```

The four adapter crates are individually formatted, linted with warnings denied, and tested. The gate builds the MLX text-preview binary and exercises a hand-authored ZIP32 envelope through the **actual CLI**, with positive text-only handling, unchanged original bytes, opaque ignored members, and failure for bad manifest/marker/CRC/stream, extra or missing members, unsupported text, traversal, and truncation. The generated payloads and JSON receipt remain in the new evidence directory. These are synthetic fixtures, not actual MathWorks exports, and no scripts or code-bearing content execute. A corrupted ignored member may still preview because it is deliberately not decoded; that is not a claim that the whole archive is trusted.

The six SLX, two FIG and one MLX witness tests requiring an authentic independently authorized transport input remain ignored by this gate. Do not mark them passed unless those separate witness requirements are met. No Windows execution or MATLAB compatibility is implied.
