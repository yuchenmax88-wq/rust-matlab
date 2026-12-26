# C29 — save, edit and reopen numeric workspace CSV
`calc` and `resume` previously wrote matrix components using fixed-point decimal even when that spelling exceeded the same CLI's 4 MiB import limit. For 16,000 copies of 1e-300, the 112,063-byte `.ruws` reopened; its 4,848,000-byte CSV did not. The snapshot was not corrupted.

The exporter first renders the existing row-major spelling, counting delimiters and the final newline. If the full member fits (including **exactly 4 MiB**) nothing changes. Otherwise it restarts just that member in Rust's shortest round-tripping exponential format; it also checks the finished member against the original read limit. Finite binary64 needs at most 17 significand digits, a signed decimal exponent of at most three digits, signs, punctuation and one delimiter per entry; even a conservative 27 bytes × 100,000 elements is under 4 MiB. Complex arrays still have two independently bounded members; neither is truncated. A numeric CSV alone does not carry units, script history, a complex pairing or provenance: retain the native workspace/project to retain those semantics.

Existing `.ruws`, JSON, indices, source archive and output names do not change. The workspace still reserves an exclusively new output directory and cleans its own files on ordinary errors. No extra hard-link requirement; no promise of instantaneous multi-file visibility or crash/power-loss recovery. Numerical failure is distinct from I/O refusal.

**Reproduce (Linux, two local offline CLI builds):**
```sh
python3 validation/check_workspace_csv_publication.py /path/to/C28/ruat /path/to/C29/ruat new-evidence.json
cargo run --locked --offline --example quality -- --full --no-bench
```
The synthetic tests compare all components, including sign bits of zero, with Python binary64 and the **old** CLI reader: original counterexample; exactly-at-limit and one-byte-over files; a full 100×1000 complex matrix with both signs of maxima and subnormals; ordinary matrices; a graph project cell edit, separate save and reopen. Oversize raw input, non-finite values, ragged data and 100,001 entries still refuse. Size-limited subprocess writes (not the user's files) check first and later errors, same-name retry and preservation of source/previous output. Linux CLI / offline WASM regression, not MATLAB or Windows verification.
