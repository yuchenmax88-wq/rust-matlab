# Mixed host v1: bounded scale and compile-reuse verification (C7c)

This is a release-API validation harness, not a production runtime change. It
requires the opt-in `runtime-mixed-host-experimental` feature introduced in
C7b2. It uses the existing immutable plan, typed builder, common scheduler,
sparse stage and repeat host APIs; it does not increase any existing product
limit or add a script language, solver, serializer, backend or dependency.

## Reproduce deterministic checks

Build one executable, using the Rust toolchain and offline lockfile already
used by the repository:

```sh
cargo build --locked --offline --release --features runtime-mixed-host-experimental --example typed_mixed_scale
target/release/examples/typed_mixed_scale check --tier core --evidence-dir c7c-core
python -I -B validation/runtime-mixed-scale-v1.py core c7c-core
target/release/examples/typed_mixed_scale check --tier boundary --evidence-dir c7c-boundary
python -I -B validation/runtime-mixed-scale-v1.py boundary c7c-boundary
```

On Windows use the `.exe` suffix and the normal Windows executable path. The
same checks also run in the opt-in release CI profile; timings from different
profiles are not compared. Each evidence directory must be new; the harness
will not overwrite previous evidence. Omit `--evidence-dir` for the Rust
checks alone (independent external scoring needs the raw evidence).

The frozen public reference is baseline C7b2 R2 main
`75d3d850eaa0767aff4c234431b30c421f12cbda`. The independent standard-library
oracle uses exact dyadic values and fixed source/price encodings, not
candidate results to derive expectations. The nine verified plan identities
are recorded separately in `validation/runtime-mixed-scale-ids-v1.json`.
These were checked on the published reference at compile/quote time before
the C7c scale runs. A hypothetical quote is not an admitted execution.

Core cases: 128-element vectors covering zero MAX, all-call (owned and shared
N/Z), one-call, equality/no-call and N=0; 4,096-element vectors at MAX1 and
MAX6; 16,384-element vectors at MAX6 (owned and actual column view). The core
also checks resident/work one-short refusal and recovery, a pre-cancelled
actual scale invocation and recovery, and the real sparse diagonal 4,096-row
producer -> mixed host -> existing typed repeat path with direct Handle
handoff. The sparse matrix is not densified. These are separate transactions,
not an externally atomic pipeline.

The boundary tier checks an actual owned 100,000-element vector at MAX1,
payload one-short refusal and exact recovery, the same element count at MAX2
and actual N=0 refusing the conservative hard payload cap, and the existing
100,001-element declaration / 100,000-by-2 dense backing refusal. The 33,259
and 33,260-element MAX6 plans are **quote-only** boundaries: the hypothetical
payload is respectively 128 bytes below and 376 bytes above the existing
16 MiB cap; their numerical jobs are not executed. A refused expected-success
case is a failed validation, never silently widened or omitted.

Evidence uses fixed synthetic case names, line-oriented `records.tsv`, and
actual binary64 lane words in little-endian u64 files. Every actual lane word
(including signed zero), all eight mixed bindings, descriptor/backing/alias
relationships, unchanged caller inputs, all 49 production price fields and
actual mixed receipt fields are compared. The separate legacy sparse receipt
has an ordinary-storage-only `generated_dense_bytes` field: native SpMV
allocation is tracked by its own sparse capacity trace, not this field.
Check actual output backing and sparse local peak instead of inferring no
allocation. The scorer independently verifies exact CSC arrays and direct
numeric results; separate legacy RepeatReceipt counters are preserved. No
pointer addresses or private input data are emitted.

## Separate same-build compile-amortization timing

Use the *same* optimized executable built above for both arms:

```sh
target/release/examples/typed_mixed_scale bench --workload m128 --evidence-dir c7c-time-128
python -I -B validation/runtime-mixed-scale-v1.py timing c7c-time-128
target/release/examples/typed_mixed_scale bench --workload m16384 --evidence-dir c7c-time-16384
python -I -B validation/runtime-mixed-scale-v1.py timing c7c-time-16384
```

Each owned workload uses MAX6, N6, and six actual selected calls. Arm A
constructs and compiles a fresh plan and executes once; arm B actually
executes using one immutable plan compiled before timing. Inputs, exact
limits, toolchain, binary and numerical mode are identical. The measured
per-job operation segment covers plan construction or selection and actual
execute. Full correctness verification happens outside the measured
segments; a second timed segment includes actual black_box/drop of result
and the fresh plan lifetime. A reused plan stays retained. The batch total
sums these segments, not a wall-clock interval containing verification.
Calibration and measurements preserve all observations without outlier
discard. Untimed warmups explicitly record their actual order/count, not
fabricated durations.

There are five preliminary single-job warmups per arm, five pilot pairs
of eight jobs per arm, five fixed-N warmup pairs, then 31 paired measured
batches at one common calibrated fixed N (ceil toward 0.15 s on faster arm,
maximum 512). The fixed xorshift/Fisher-Yates order seed is
`0xC7C20261228`, with 16 AB and 15 BA pairs. Separately report 31
single-job compile-only samples; do not subtract different sample sets.
The scorer computes exact Fraction paired A/B median, a deterministic
10,000-resample paired bootstrap interval, nearest-rank 30th of 31
batch-normalized p95s and descriptive compile-only median. A compile-once
amortization claim requires adequate measurement precision (20 ms floor),
both paired median and lower 95% bound >= 1.03, and reused p95 <= 1.05 times
fresh p95. A timing HOLD does not relax or imply a correctness failure.
This deliberately benchmarks only compile amortization at two workloads,
not a faster arithmetic kernel or user-request latency p95. No timing
threshold is enforced in CI.

For separate Linux process peak RSS observations (three independent processes
per mode), use the same executable and record full external time output:

```sh
for mode in compile-hold reuse-drop retain-one; do
  for run in 1 2 3; do
    /usr/bin/time -v -o "rss-$mode-$run.time.txt" -- \
      target/release/examples/typed_mixed_scale --rss-mode "$mode" --m 16384 --max 6 \
      >"rss-$mode-$run.stdout.txt" 2>"rss-$mode-$run.stderr.txt"
  done
done
```

Compile-hold constructs no actual input arrays. Reuse-drop executes eight
actual jobs and drops each result; retain-one retains the first actual result
through seven further actual jobs then releases it. These are separate
process observations. Record binary SHA-256, exact Rust toolchain, CPU/OS/RAM,
profile and invocation. RSS includes the process/allocator and other storage;
do not subtract observations to claim exact allocator bytes or confuse RSS
with mixed logical backing B/actual numeric peak/final capacity.

The scope is existing f64 dense vectors and native sparse handle
interoperability, bounded MAX/capacity/cancellation and same-build plan
reuse. It does not claim 100,000-by-100,000 dense matrices, general 100k
matrix operations, arbitrary MATLAB compatibility, MATLAB performance,
parallel acceleration, general memory use, or a formal product release.

## Observed evidence (Linux, 2026-12-28 China time)

The release example was built with Rust 1.100.1, x86_64 Linux, on the same
hosted AMD EPYC 9V74 CPU allocation for both arms (9 reported logical
processors; topology/quota and frequency control unavailable). The actual
executable SHA-256 was
`157cb4ddf06fcb7d458ee3026d2ecb0b0a7ae7597dac3faa3a3cb8891393322f`.
The public deterministic raw scorer consumed 264 core and 38 boundary
binary word files. An independent separately written scorer verified
all 302 raw files, 2,351,779 actual words, and every declared TSV field
(5,716 core plus 925 boundary). It checked the exact nine price identities,
all 49 price fields, input/return/alias identities, capacities, receipt
fields and refused cases against a reference fixed before execution.
A separate optimized verifier on the original published C7b2 source
passed its three integration tests, including 11 public and 2 independently
held-out positive cases, actual one-short/cancellation and recovery controls,
and 2,477,857 direct lane comparisons. The hidden fixture contents are not
part of this public evidence. Both failures and actual recovery were tested.

| Actual owned workload | MAX / chosen calls | B bytes (logical bound) | P bytes (logical bound) | Tagged numeric peak / final bytes |
|---|---:|---:|---:|---:|
| 16,384 | 6 / 6 | 1,048,648 | 8,272,088 | 524,320 / 393,248 |
| 100,000 | 1 / 1 | 2,400,032 | 14,408,592 | 2,400,032 / 2,400,032 |

The 16,384-element external column view was also actually executed with six
calls. All tested mixed native input/frame/return numeric copy counters were
zero. A 100,000-element, MAX2 plan has P=21,609,784; the actual run with N=0
refused before numerical kernels due to the unchanged 16 MiB hard limit.
These are vector operations, not square matrix solves. In the 4,096-row
sparse cross-stage example the native SpMV output has actual 32,768 bytes
of owned dense backing and the native stage peak is 262,152 bytes. The
legacy generic dense counter is **0** because its observation path returns
early for the sparse Trace. This is a legacy receipt coverage defect, not
zero allocation or a mathematical failure. A first scorer assertion exposed
the mismatch; the old-counter scope was independently reviewed before the
scorer was corrected. The mixed-runtime resource oracle and actual
arithmetic were unchanged. A later first-class CSC work order must use
explicit route-aware accounting rather than silently reinterpreting the
legacy counter.

| Paired workload | Common N | Fresh median / reused median (ms/job, batch normalized) | Paired median fresh/reused | 95% paired bootstrap interval | Fresh / reused p95 (ms/job, batch normalized) | Gate |
|---|---:|---:|---:|---:|---:|---|
| 128 × 1, MAX6 | 188 | 1.2064 / 0.6057 | 2.0102 | [1.9778, 2.0243] | 1.3432 / 0.6671 | GO |
| 16,384 × 1, MAX6 | 50 | 3.6428 / 3.0250 | 1.2039 | [1.1960, 1.2124] | 3.8091 / 3.2415 | GO |

Both workloads satisfied the frozen precision, paired median, lower
confidence and p95 constraints. Independent scorer results agree. These
are **compile-once amortization** ratios with validation outside timed
segments; not improved numerical-kernel speed, whole-program latency or
MATLAB comparisons. The compile-only median (operation plus teardown)
was 0.561888 and 0.568057 ms/job, respectively. The [public raw records,
score reports, and environment metadata](../validation/runtime-mixed-scale-evidence-v1)
are retained, and the scorer can reproduce both scores directly.

The hosted image did not contain GNU `/usr/bin/time`; the attempted launch
failed before running the benchmark. An alternative Linux child
`wait4`/rusage observation was therefore recorded, not represented as GNU
time. Initial Python-launch observations all returned 8,832 KiB, obscuring
differences with a possible inherited pre-exec floor. A minimal
[fork→exec→wait4 helper](../validation/runtime-mixed-scale-evidence-v1/rss/wait4.c)
recorded three fresh runs per mode: compile-hold 1,604/1,592/1,596 KiB;
reuse-drop 2,232/2,260/2,312 KiB; retain-one 2,388/2,348/2,440 KiB.
Both sets of observations are retained. These are observed process peaks
including the validator and possible pre-exec floor; no RSS gate or
allocator-byte inference, no subtraction, and no memory-advantage claim.

C7c adds a deterministic example, raw synthetic evidence/scorers and
Linux/Windows opt-in correctness jobs. It changes no production source,
algorithm, limits, legacy profile IDs or formal RC. Local regression
result: default 733 / original runtime 810 / new mixed-host feature 815 tests passed, zero failures and two ignored in each configuration; strict Clippy, 49/49 ideal numerical acceptance, actual Node/WASM FFT 8,074 bit components, old 13-part regression and all seven previous reference artifacts byte-identical, plus 17 prior raw responses, rebuilt typed host and 131,072-byte source boundary exact. The release part initially paused for a full disk after the default and feature tests completed; the generated debug build was removed, and the remaining exact same-source release checks were resumed without changing inputs or thresholds. New remote C7c CI is configured and is
not represented as observed until the jobs complete. The previous C7b2
published source passed all ten GitHub Linux/Windows jobs
([default](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52135227467)
and [opt-in](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52135227466)).

## 中文说明

C7c 是公开可选 Rust 宿主 API 的真实规模和复用验证，不修改生产内核、算法、资源
上限或 RC。已有统一编译、调度、稀疏阶段与重复执行 API 被原样调用。上方命令可
离线重新构建、跑 core/boundary 并独立核对原始二进制字值；证据目录必须是新目录。
全部数字为合成验证用例，不涉及用户私有模型。

Linux 实际 Release 核验：128、4096、16384、100000 元素规模；16384 的独立列视图
真实执行六轮，100000 实际一轮成功，而潜在 MAX2 即使请求 N0 也因 P=21,609,784
超过原 16 MiB 限额而明确拒绝。33259/33260 的 MAX6 边界仅验证计划报价，不声称
实际执行。独立运行于原始公开 C7b2 源码的 3 项集成测试全部通过，含 13 个正例及
短资源、取消、恢复等控制，共逐值核对 2,477,857 项。另一个独立原始记录评分器对
最终示例实际产生的 302 个文件、2,351,779 个实际字值和 6,641 个 TSV 字段完成核对；
全部 49 个价格字段以及实际数值、别名、容量和回滚记录一致。

4096 行真实稀疏→混合→重复执行直接传递 Handle，未将稀疏矩阵转为稠密。
旧阶段的通用 `generated_dense_bytes` 字段不统计原生 SpMV 的实际输出，原生
Trace 已计容量；真实 Y 占 32,768 字节、峰值 262,152 字节。这是旧收据覆盖缺口，
不是零分配或精度问题，后续一等 CSC 统一运行时将增加独立且符合实际路线的统计，
不偷改原有收据口径。

同一优化二进制、同一精度和相同输入，在冻结 31 组配对测试中：128 元素复用编译
计划的配对速度比 2.0102（95% 区间 1.9778–2.0243），16384 元素为 1.2039
（1.1960–1.2124）；两组均通过预设精度、区间和批次 p95 门禁。只证明这两项任务
的编译复用效益，非 MATLAB 比较、非通用算子性能或整程序速度。原始计时和独立
复算评分均已入库。GNU time 不在当前云端环境，独立进程 RSS 改作明确注明的
Linux wait4 辅助观测，不做精确内存分配推断。

既有代码回归：默认/原运行时/新混合宿主分别 733/810/815 项通过，均零失败、两项忽略；严格 Clippy、49/49 理想验收、实际 Node/WASM FFT 8,074 位值、旧十三项回归、七个已验证产物逐字节一致、原始 17 响应和原 typed-host、131,072 字节边界一致。发布回归曾因云端磁盘满暂停，清理已结束的生成物后按原门槛续跑，无源码或阈值变化。前一阶段 C7b2 已确认 GitHub
Linux/Windows 全 10 项 CI 成功；本次新增规模验证 CI 仅配置，必须等实际结果。
当前无任意大规模矩阵、全 MATLAB 语言、普遍性能或正式版承诺。
