# A04-01b · Measured LU reuse

[中文说明](#中文说明) · [Reusable native LU](NV-A04-01-LU.md)

![Measured Numveris native LU factor reuse](assets/numveris-lu-reuse-proof.svg)

## Scope

This benchmark compares **two execution policies of the same Numveris ordinary finite F64 backend**: factoring A for every RHS versus factoring A once and reusing its immutable factor for multiple separate RHS solves. It does not compare Numveris with MATLAB, BLAS, a certified solver, or another algorithm. Tested product source: [4af3bfa](https://github.com/yuchenmax88-wq/rust-matlab/commit/4af3bfab909835c9d78e785f4e336061bce735e3). The benchmark was built as a separate example in an isolated source copy; the numerical backend was unchanged.

## Actual results

| Workload | Repeated factor median group time | Factor-once median group time | Median paired ratio | Paired bootstrap 95% interval | Gate |
|---|---:|---:|---:|---:|---|
| n=32, p=1 | 0.124 ms | 0.124 ms | 1.001× | 0.995–1.003× | Descriptive |
| n=128, p=8 | 26.49 ms | 3.51 ms | **7.56×** | 7.52–7.58× | Scoped GO |
| n=256, p=16 | 328.25 ms | 21.97 ms | **14.89×** | 14.82–14.95× | Scoped GO |

Time is elapsed wall time for actual public operations and their teardown, per complete group of p solutions. The ratio is the median of 31 paired ratios; the separate group medians need not divide to exactly that ratio. Both primary n128/n256 passed the fixed median ≥2×, bootstrap lower ≥1.5×, precision and p95 tail gates. Same factor profile and all result words matched the frozen independent binary64 reference in every measured call. All 31 untrimmed pairs and orders are retained.

One RHS has no meaningful factor reuse benefit. Comparing one factor + separate RHS calls against one factor + a matrix RHS gave paired ratios 1.000× (n128) and 1.001× (n256); comparing already-existing-factor warm separate/matrix RHS gave 1.022× and 1.008×. None met the predefined 1.03× secondary threshold. The n32 warm comparison did not meet the calibration precision floor. We report these HOLDs, not just the positive cases.

## Cost and capacity

| Workload | Logical factor work (one call) | Logical single-RHS solve work | Numeric resident factor / single / multi (bytes) |
|---|---:|---:|---|
| n32 p1 | 128,499 | 6,806 | 16,640 / 17,152 / 17,152 |
| n128 p8 | 5,173,407 | 77,894 | 263,168 / 265,216 / 279,552 |
| n256 p16 | 37,461,151 | 301,702 | 1,050,624 / 1,054,720 / 1,116,160 |

These are actual checked logical resource prices and resident numeric owner capacities per invocation from the fixed public workload; the repeated and reused single-RHS streaming policies have the same peak numeric capacity. Their time difference comes from doing coefficient factorization p times rather than once. An entire group is a sequence of independent API transactions, not permission to exceed the 40M per-invocation work cap.

Whole-child CPU/RSS was measured separately with Linux wait4 using identical group counts for both arms, including startup, initialization, full raw result validation and teardown. At n128, 512 groups took 13.631 CPU seconds (repeated factor) versus 1.874 (reuse), 7.27×. At n256, 60 groups took 19.942 versus 1.390 CPU seconds, 14.34×. These are single separate whole-process snapshots per arm/workload, not a CPU confidence interval. Whole-child RSS high-water was about 7.3 thousand KiB for these runs, not invocation numeric capacity and not a demonstrated memory saving.

## Method and reproducibility

Public deterministic dense diagonally dominant dyadic input with cyclic row permutation and known exact X, m=n. A and separate B columns were exact native owned arrays; matrix B had identical concatenated column-major words. Independent Python reference calculated separately rounded ordinary factor/solve results and exact rational residual/condition-bound checks before any measurement. No product outputs were used for expected values. Timing preceded by correctness-only GO for all five arms: R factor-each, F cold factor-reuse, M cold multi-RHS, W warm separate, WM warm matrix.

Same isolated cloud Linux machine, one permitted logical CPU pinned with taskset (AMD EPYC 9V74 reported model, not an assertion of dedicated physical hardware); rustc 1.100.1 release, locked offline. lscpu/cgroup counters unavailable in the sandbox, so no claimed fixed frequency, hardware-wide rate or guaranteed exclusivity. Five warmups, five calibration pairs, frozen N from both slow/fast target intervals and cap512, then 31 deterministic randomized AB/BA pairs; no trimming or retuning. Actual time segments include public factor/solve and output/factor destruction; setup and raw validation excluded. CPU/RSS measured in separate complete processes, not inferred from wall timers.

Public [benchmark source](../validation/runtime-factor-perf/runner.rs), [dataset generator](../validation/runtime-factor-perf/dataset.py), [strict independent scorer](../validation/runtime-factor-perf/score.py), [all paired results](../validation/runtime-factor-perf/timing-proof.json), [CPU/RSS results](../validation/runtime-factor-perf/cpu-proof.json), and [raw synthetic results archive](../validation/runtime-factor-perf/raw-public-results.tar.gz). Raw archive includes all correctness/timing/factor-only rows and synthetic output words, CPU stdout/stderr and wait4 receipts with only command paths and PIDs sanitized. Numeric data, actual output hashes and timing/CPU/RSS fields are unchanged. Public proof SHA-256: 945dbf93e7c32ae93ed9a1a5cec40ee1a44334cbbbd25cb894a366146e0becfc (timing report), bef4fb69b41b11dde1214e8d9fe75de0798e95c809ed418691009ee327831efd (raw archive). Original benchmark binary SHA-256 was 5c9a9123aa42d1aa5448faa0c21dbb1b743a6dedf22364503d0b1b96ccda68f7; binary not redistributed.

Recalculate the archived scores without running the product:

    cd validation/runtime-factor-perf
    python -I -B dataset.py --out data
    mkdir results
    tar -xzf raw-public-results.tar.gz -C results
    python -I -B score.py --data data --results results --out rescored.json
    cmp timing-proof.json rescored.json
    python -I -B cpu-score.py data results timing-proof.json rescored-cpu.json
    cmp cpu-proof.json rescored-cpu.json

For a new same-profile run, use an isolated project copy, copy validation/runtime-factor-perf/runner.rs to examples/typed_lu_scale.rs, append an example stanza to Cargo.toml:

    [[example]]
    name = "typed_lu_scale"
    required-features = ["runtime-factor-experimental"]

Build with cargo build --locked --offline --release --features runtime-factor-experimental --example typed_lu_scale. The runner exposes --mode correctness --data <workload> --out-dir <fresh-dir> and --mode timing --data <workload> --comparison refactor-reuse|reuse-matrix|warm-matrix, plus factor-only and CPU/RSS modes. Verify correctness output and exact receipts first, use a fresh results directory, do not change the calibration/gate based on results. The Linux wait4.py/cpu-score.py scripts provide the separate actual process CPU/RSS procedure.

## Windows verifier transport

The original A04 Windows native tests and optimized build succeeded (841 passed, 0 failed, 2 ignored); its subsequent Python reference SHA assertion failed. This update canonicalizes captured CRLF stdout to LF before the existing frozen digest assertion, rejecting stray CR. Linux actual verifier and simulated CRLF transport replay pass; Windows CI is rerun, not claimed before evidence. No numerical expected data, kernel or RC artifact changes.

## 中文说明

本次仅比较同一套 Numveris 普通 F64 LU 后端的两种策略：每个右端重新分解，
或分解一次后复用因子逐列求解。128 阶、8 个右端的实际组耗时中位数 26.49→3.51 ms，
配对中位加速 7.56 倍；256 阶、16 个右端 328.25→21.97 ms，配对中位加速 14.89 倍。
31 组随机配对、同一台云端机器的一个允许逻辑 CPU、同一普通 F64 内核及精度，公开合成
数据的完整输出逐位一致。两组达到预先设定的速度、置信区间及尾部耗时门禁。

32 阶、单个右端基本无收益，描述性数据不作为性能主张。已复用因子后，将多个右端合成矩阵
的增益没有达到独立验收阈值；热路径 32 阶精度下限未达，明确 HOLD。CPU/RSS 为独立完整
子进程测量，含初始化、验证及释放，非单次运算计时。128、256 阶的重复/复用进程 CPU 比值
约 7.27、14.34，进程内存峰值约 7.3 千 KiB；不据此宣称内存节省。每种策略、每项规模仅一个
CPU/RSS 进程快照，不是多次重复测得的置信区间。逻辑资源容量/工作量与实际计时分别报告。
公开原始配对记录及独立复算链接见上文；无隐藏值或私有机器标识。

Windows 原生 841 项测试零失败，但最后 Python 参考摘要校验失败；本次仅对输出传输 CRLF→LF
规范化，保持冻结摘要和数值完全不变，Linux 实际及模拟 CRLF 复跑通过，Windows 新 CI 待验证。
没有改变已发布 RC。

**本次验证的是架构消除重复计算的实际收益，不是 MATLAB 性能对比。** 下一步进入可复用列主元
Householder QR、进一步完善通用线性代数及大型工程闭环。
