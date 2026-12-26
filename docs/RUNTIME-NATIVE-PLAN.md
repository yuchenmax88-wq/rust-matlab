# Native execution plans: R6–R7 development evidence

[English](#design) | [简体中文](#中文说明)

## Design

The explicitly enabled `ordinary-f64-v1` experimental runtime now owns finite
F64 dense backing as native typed allocations. Its immutable compiled literals
share the same backing across execution, plan clones, views and committed
results. It does not retain a complete wire-format mirror of those literals.
Only the existing numeric subset is admitted: real finite rank-2 values,
bounded indexing and explicit ordinary GEMM. This is not a change to the
default `calc`, the RC package, arithmetic profile, or MAT exchange API.

The private plan seal binds version, source digest, input signatures, each
instruction's opcode/operands/type/shape/span, literal raw little-endian SHA-256
and ordered bindings. Fixed-size, domain-separated binary records replace a
whole-plan Debug string. The verifier independently checks the actual literal
backing/digest, shape, type and capacity, limits and instruction semantics before
execution. The private seal is consistency checking, not authentication of
untrusted compiler artifacts or a persistent IR ABI. Literal words are bounded
by the existing 8,192-token admission budget, including both arms of the private
structured-control prototype. No larger public matrix or source limit is
introduced.

One-shot JSON retains the existing `created_dense_*` counts of allocations from
compilation and execution combined. Internal replay separates shared plan
literal references from actual new execution allocations. The estimated payload,
retained backing, work and cancellation boundaries remain conservative. These
are not a process RSS limit: source/token/AST data, metadata, allocator overhead
and output serialization have distinct scopes.

## Correctness and observed performance

The independent native release oracle exercises 18 GEMM cases: 14 admitted
with 611 exact serial binary64 result lanes and independent Fraction error
bounds; four nonfinite cases are refused. It also tests 36 literal routes and
a complete 100,000-element output. The R7 candidate retains 141 library
tests and three experimental CLI tests, including signed-zero mutation, replay
identity, view lifetime, resource refusal and cumulative literal-word checking.

An initial R6 typed-storage-only change did not meet the fixed speed target.
The R6 diagnostic build found repeated private plan fingerprints dominating
the 60×60 synthetic case (median ~8.024 ms of ~10.863 ms in-process measured
diagnostic time). That diagnostic was test-only and is not a performance gate.
R7 replaces the repeated large plan representation with native typed constants
and bounded binary records before retesting the identical gate.

Fixed Linux x86-64, same-host R5 versus R7 release executables, from process launch
through complete JSON output, five warmup pairs and twenty timed ABBA pairs
per case. All 350 samples (70 warmup, 280 timed) and 14 preflight executions
matched complete output bytes within each case, with exit 0 and empty stderr.
The fixed threshold is geometric mean of paired-median speed ratios for the
three square workloads ≥1.05; each case must also meet its predeclared
non-regression bound. All seven median gates pass for R7.

| Synthetic dimensions (m×k×n) | R5 median ms | R7 median ms | Paired median speed ratio |
|---|---:|---:|---:|
| 2×2×2 | 1.247 | 1.263 | 0.996× |
| 17×33×35 | 3.828 | 2.118 | 1.824× |
| 32×32×32 | 4.366 | 2.325 | 1.884× |
| 48×48×48 | 8.451 | 3.970 | 2.142× |
| 60×60×60 | 12.616 | 5.746 | 2.152× |
| 8×256×8 | 7.595 | 3.513 | 2.139× |
| 250×1×400 | 11.768 | 11.580 | 1.038× |

R6 failed the same compute-cohort criterion (0.995524×); R7 achieved
2.055463×. Not every individual sample is faster. The final case is dominated
by a large output and is not a general matrix-multiplication speed result.
These are observations on small fixed synthetic workloads, **not** a
comparison against MATLAB, a GEMM-only benchmark, a memory-usage measurement,
a universal speed guarantee or cross-platform timing validation.

Reproduce or inspect the frozen gate: [benchmark runner](../validation/f3-ordinary/r6-cli-bench-r2.py),
[R6 hold samples](../validation/f3-ordinary/r6-native-storage-hold.jsonl),
[R7 pass samples](../validation/f3-ordinary/r7-native-plan-pass.jsonl).
The two published JSONL records remove only local binary path strings from
the original preregistration; sampled timings, case definitions, digests,
thresholds, order and decisions are unchanged. The executable hashes identify
the actual measured binaries. Provide two locally built, comparable release
binaries and a new output path to the runner on an otherwise idle host.
The Linux full non-benchmark quality gate passed 699 tests (0 failed, 2
ignored), 49/49 numerical acceptance checks and the embedded offline WASM/Node
checks. Cross-platform CI is separate from this timing observation; the RC
release is unchanged.

## 中文说明

R6–R7 面向新一代原生运行时：有限 F64 稠密值以原生类型缓冲区存储，
编译常量、计划克隆、执行与视图共享不可变 backing，避免相同常量再保存整份
字节镜像或重复解码。实验入口仍需显式开启，保持原来的普通 F64 算术、二维
有限值、索引与矩阵乘法范围；默认 `calc`、交换格式和公开 RC 不变。

私有计划封印改为定长、有域隔离的二进制记录，覆盖版本、源摘要、输入、每条
指令的操作码/参数/类型/形状/位置、字面量原始位 SHA-256 及绑定顺序。每次验
证独立重算真实常量摘要并检查类型、容量、工作量和语义。封印只提供私有计划
的一致性检查，不是外部文件来源认证。常量总词数仍受原 8192 词法项约束，
私有条件分支的两侧合计检查；资源限额没有扩大。一键 CLI 的旧收据按编译和
执行产生的实际 backing 合计，内部重复执行单独记录共享常量引用和新增分配。
逻辑预算不等同于整个进程的实际峰值内存。

独立原生发布版对拍：18 个 GEMM 算例中 14 个接受（611 个输出位值及
Fraction 独立误差界），4 个非有限正确拒绝；36 个字面量路径、10 万元素完整
输出通过。候选 141 个库测试、3 个实验 CLI 测试通过，包括指针复用、带符号零
篡改、视图寿命、容量及分支总常量预算。

R6 仅修改数据存储时未达原定性能门槛。独立测试模式分阶段诊断发现，
60×60 算例约 10.863 ms 的进程内诊断耗时中，反复生成计划指纹约 8.024 ms。
R7 改进该结构后，用完全相同的固定测试与阈值重新实测。
上表为同一 Linux x86-64 云端环境、R5 与 R7 发布版命令从进程启动到完整
JSON 输出的中位耗时及配对中位速度比：每组 5 对预热、20 对 ABBA 计时，
7 组共 350 次运行加 14 次预检，完整输出逐字节一致、退出 0、stderr 为空。
三组方阵配对中位速度比几何均值门槛仍为 1.05，R6 只有 0.995524，
R7 达到 2.055463；全部七组中位不退化门槛满足，但不是每次运行都更快。

可复现脚本和原始采样记录见上方链接，公开记录仅去除本地二进制文件路径，
保留数据、哈希、顺序、阈值和结论。**这不是与 MATLAB 的对拍，不是 GEMM
单独的运行时间，也不是任意规模、平台或内存性能的承诺。** 正确性与跨平台
门禁独立于性能测试。Linux 全量无性能门禁 699 通过、0 失败、2 忽略，
49/49 数值验收及离线 WASM/Node 通过；跨平台 CI 另行核验，RC 不变。
