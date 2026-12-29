# Historical bounded dense REPL transaction gate (retired)

This evidence describes the superseded bounded dense default. It is not a
current executable acceptance gate: C3a selects the verified native runtime
without fallback. Current coverage is in `tests/typed_repl_cli.rs`,
`validation/native-constructors/public-smoke.py`, `validation/native-session/`
and the native control/function persistent gates. Do not preserve retired
semantics to pass this historical oracle.

Generate synthetic cases and exercise the actual executable over standard input:
```sh
python -B reference.py
python -B run.py /path/to/ruat
```

12 actual sessions (49 structured records), including persistent column-major GEMM, COW/alias semantics, compile/execution/serialization rollback, true backing reuse at a resident cap of 8 bytes, controls and missing bindings, CRLF/EOF/quit framing, invalid UTF-8/oversized line recovery, exact source digests, bounded responses and malformed flags. All normal per-line errors produce one structured stdout JSON record; no prompts or partial results.
