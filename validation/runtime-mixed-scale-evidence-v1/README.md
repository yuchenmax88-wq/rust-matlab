# C7c recorded synthetic timing and memory observations

Source baseline: `75d3d850eaa0767aff4c234431b30c421f12cbda`. An additional
validation-only release example was built from that exact production source.
See [the C7c contract and measurements](../../docs/NV-A03E0C-C7C-SCALE-AND-REUSE.md).

Run from the repository root to recompute the two published summaries:

```sh
python -I -B validation/runtime-mixed-scale-v1.py timing validation/runtime-mixed-scale-evidence-v1/m128
python -I -B validation/runtime-mixed-scale-v1.py timing validation/runtime-mixed-scale-evidence-v1/m16384
```

Both `records.tsv` files are the original untrimmed paired measurements,
including warmup ordering, calibration, 31 fixed measurement pairs, and
compile-only samples. The JSON summaries are the computed frozen scores.
`environment.txt` records the actual build/hardware observations; an
internal executable path was replaced with its basename, not the hash.

The `rss` directory contains separate actual fresh-process observations.
GNU time was absent on the hosted machine, so the original GNU invocation
could not run. The Python launcher observations are retained (all 8,832 KiB,
a possible inherited pre-exec high-water floor); the smaller C launcher
samples the same Linux `wait4` child peak metric with lower parent overhead.
These are observed process peaks, not allocator memory, and do not imply
an RSS advantage. No timing/RSS threshold runs in CI.
