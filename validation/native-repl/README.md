# Independent typed REPL transaction gate

Generate synthetic cases and exercise the actual executable over standard input:
```sh
python -B reference.py
python -B run.py /path/to/ruat
```

12 actual sessions (49 structured records), including persistent column-major GEMM, COW/alias semantics, compile/execution/serialization rollback, true backing reuse at a resident cap of 8 bytes, controls and missing bindings, CRLF/EOF/quit framing, invalid UTF-8/oversized line recovery, exact source digests, bounded responses and malformed flags. All normal per-line errors produce one structured stdout JSON record; no prompts or partial results.
