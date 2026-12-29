# Portable ordinary GEMM performance baseline (Linux, 2026-12-29)

A diagnostic, not a MATLAB benchmark or an end-to-end CLI/ledger benchmark. The standalone safe Rust adapter calls the exact ordinary shared arithmetic core using `NoMonitor`; existing tracking and admission are not timed. Inputs and output capacities are allocated before timing, I/O and independent checking are outside timing. NumPy `matmul(out=...)` includes its BLAS dispatch and packing. Both processes are pinned to the same allowed CPU, BLAS reports one thread, and inputs are identical exact dyadic grids. This is not a requirement that all generic floating-point results be bit identical; this selected grid makes all dot products exact. The benchmark does not measure physical peak memory.

## Actual observed medians (milliseconds)

| m × k × n | NumPy/OpenBLAS | Rust portable size profile (full) | Portable O3 (full, separate run) | O3 vs size in diagnostic |
|---|---:|---:|---:|---:|
| 257 × 193 × 129 | 0.2551 | 4.1983 | 1.5841 | 2.71× |
| 512 × 512 × 512 | 5.3775 | 81.8306 | 27.4574 | 2.96× |
| 513 × 257 × 385 | 1.9899 | 30.1024 | 11.7052 | 2.65× |
| 1024 × 1024 × 1024 | 41.3828 | 652.7252 | 217.6279 | 3.05× |
| 100003 × 3 × 2 | 0.0488 | 0.7170 | 0.3986 | 1.79× |

The O3 diagnostic repeats the size and BLAS baselines in the same comparison run; its ratio uses those repeated medians, not the first-run numbers in the table. The first run's full Rust time was 14.7–16.5× OpenBLAS; after portable O3 it remained 5.0–7.57× in the independent diagnostic run. All 1,741,384 unique output words agreed in the first run, with 17,955 independent integer dot-product sample positions per Rust mode; both full and math-only raw buffers were checked. The diagnostic O3 full outputs also agreed. Rust portable size and O3 benchmark executables were 321,312 and 334,552 bytes respectively, not full product sizes. NumPy 2.3.5 / OpenBLAS 0.3.30, rustc 1.100.1, x86_64 Linux. No specialized native CPU flags or parallelism used. `portable-release-s.jsonl` and `portable-o3-diagnostic.jsonl` preserve the actual timing and validation data; host library filesystem paths were omitted and the diagnostic label clarified to portable O3. Timings are observations, not guarantees.

## Reproduce

From repository root, copy the benchmark files and exact shared core into a new working folder; do not change production arithmetic to run the adapter. Example Linux commands:

```sh
mkdir -p /tmp/numveris-gemm-baseline
cp validation/native-gemm-performance-baseline/{bench.rs,run.py} /tmp/numveris-gemm-baseline/
cp src/matrix/f3_ordinary/core.rs /tmp/numveris-gemm-baseline/
cd /tmp/numveris-gemm-baseline
sha256sum core.rs
rustc --edition=2024 --crate-name nv_bench -C opt-level=s -C lto=fat -C codegen-units=1 -C strip=symbols bench.rs -o bench-s
rustc --edition=2024 --crate-name nv_bench -C opt-level=3 -C lto=fat -C codegen-units=1 -C strip=symbols bench.rs -o bench-o3
cpu=$(python -c 'import os; print(min(os.sched_getaffinity(0)))')
taskset -c "$cpu" python -I -B run.py --binary "$PWD/bench-s" --repeats 7
taskset -c "$cpu" python -I -B run.py --binary "$PWD/bench-s" --portable-o3-binary "$PWD/bench-o3" --repeats 7
```

Requires separately available NumPy and threadpoolctl for the external comparison only; neither is a product dependency. The exact core for this observation has SHA256 `514c74fddb77d958ad651f8cbc729e449965cb427ae3c6675e1b547c06333e5d`.

中文：这是同机、同一 CPU、单线程、独立进程的普通 GEMM 内核对照，不是 MATLAB、全软件或资源账本跑分。当前普通内核结果在选定精确二进制网格全部正确，速度差距仍明显。便携 O3 的实际改善值得先做正式发行门禁，再推进分块、向量化和经过独立误差验证的现代默认数值后端；严格可复现模式应是明确选择。未切换产品默认配置、没有宣称跑赢 MATLAB。
