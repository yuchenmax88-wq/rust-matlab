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

## Current native release profile: actual end-to-end CLI comparison

After the profile-only migration, a second independent same-host test compared the exact C1 size-optimized CLI and P0 portable O3 CLI (identical numerical source and current contracts) on a pinned single allowed CPU. It generated two finite `NVDENSE1` carriers, computed `Y=gemm_f64(A,B)`, and streamed the selected `NVDENSE1` result. The two executables' outputs and stdout were byte-identical in all 42 actual runs (2 warmups + 5 timed pairs for each of three sizes, alternating order). Each workload checked 337 independent exact integer/rational dot products. Full result files had 65,536, 262,144 and 1,048,576 numeric words respectively. Timing includes process startup, input file reading, compilation, ledger, numeric work, output streaming and metadata; it excludes input generation and external checking. It is not a MATLAB comparison or physical memory measurement.

| Matrix order | C1 size profile median | P0 O3 median | Size time / O3 time |
|---:|---:|---:|---:|
| 256 |17.925 ms|10.218 ms|1.75×|
| 512 |105.937 ms|64.912 ms|1.63×|
| 1024 |859.423 ms|401.602 ms|2.14×|

The exact Linux binary identities were C1 `c8146cc4e6b069b286aa7d7297a7e054a05c99498ec5d00995af72d19d96f52a` (3,953,496 bytes) and O3 `2e247b92be7e9aff17146b47eb41a2dcfbee84e214bf6f5f86a26373498dc1e1` (5,092,616 bytes, below the 8 MiB native artifact cap). The independently size-optimized offline module and HTML were 777,479 and 1,085,646 bytes. The full Linux quality gate including actual WASM/Node, default 1,134 passing tests, broader union 1,168 passing tests, all current public native CLI projections and both optimized session/control resource groups passed with zero failures. No Windows package-size or MATLAB claim before corresponding evidence.

[Exact native CLI script](bench-cli-profiles.py) accepts the two exact binary paths; [actual JSONL](cli-profiles-actual.jsonl) contains all measured runs, full output hashes, receipts, caps and medians. The binary hashes are pinned to this particular observation; rebuilding under a different toolchain/path need not produce identical ELF bytes.

中文：实际端到端读入两个矩阵文件、原生计算并流式写出完整结果的同机单核对照，256/512/1024阶中位耗时分别改善1.75/1.63/2.14倍；42次实际运行完整结果和响应逐字节一致。原生发行配置改为便携O3，同时独立离线WASM保持体积优化。没有宣称超越MATLAB。
