# Independent native dense streaming CLI gate

All inputs are synthetic and generated locally; the reference uses exact rational rounding. Run:

```sh
python -B reference.py
python -B run-stream.py /path/to/ruat
```

The runner checks 22 deterministic controls plus an actual two-process no-replace output race, including small aliases, nested scales, one-million-element input/output, complete binary digest/roundtrip, finite cap precedence, input immutability, no partial final output, and temporary-file cleanup. It does not claim a power-loss durability guarantee, all-platform performance or MATLAB parity. No dependencies beyond Python standard library.

Optional Linux-only supervised 10M-element file roundtrip:

```sh
python -B scale-10m.py /path/to/ruat /path/to/scratch-directory
```

Requires at least 1 GiB available disk before starting and 1 GiB available physical memory at each child launch. Uses explicit numeric resident/work/payload/disk limits plus private child-only 512 MiB address-space and 128 MiB maximum file-size limits. Actual output file is fed directly to a second run and all original bytes and SHA-256 must match after inverse scaling; each child reports wall time and Linux KiB max-RSS separately from logical accounting. Large test is not default CI.
