# Independent native multi-input GEMM calc CLI gate

All input carriers are generated from synthetic fixtures. No product source or third-party implementation is used as numerical oracle.

```sh
python -B reference.py
python -B run.py /path/to/ruat
```

19 actual controls (9 successes and 10 structured refusals): rectangular noncommuting multiplication, separate rounded product/add without FMA, same-path true owner alias vs distinct equal files, sorted input binding, scale and two successive GEMMs with exact work and payload, selected ingress, native binary file result, all four one-short resources, malformed shape/name/duplicate input, exact nonfinite input and output diagnostics without partial files. The large case performs actual 100003×2 times 2×2 GEMM with all 200006 raw result words checked against independent small-integer formulas and file SHA. JSON includes exact binary64 hex-word encoding; file output uses NVDENSE1 canonical little-endian. No MATLAB speed or arbitrary feature parity claims.
