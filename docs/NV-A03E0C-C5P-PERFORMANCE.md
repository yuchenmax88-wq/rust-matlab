# C5p · One bounded scheduler performance trial (HOLD)

English · [中文说明](#中文说明)

Production [C5](NV-A03E0C-C5-FUNCTION-SWITCH.md) runs branch, repeat and named function calls through one driver. After eight Linux/Windows CI jobs passed, we examined its measured overhead without widening the existing language or altering numerical execution.

## Method and frozen decision

The old C4 recursive function path, current C5, and one C5p research candidate were built with the same Rust 1.100.1 release profile on one Linux host. Each of two existing synthetic workloads compiled the plan once per persistent process: the nested example (three calls, four kernels) and a 64-expanded-call zero-kernel alias example. Timing includes the reused-plan API’s existing admission (including source revalidation and parsing), binding, execution and result drop; initial compilation and process startup are outside the timed region. Correct output words, signed zero and public handle identity were checked before the timed batch.

The old-only pilot froze 1,362 and 216 executions per batch, respectively. Each measured comparison used 31 balanced randomized AB/BA pairs per workload, five warmup batches per process, both processes pinned to the same CPU and alternating with no concurrent build. Every elapsed sample was retained; the minimum timed comparison batch exceeded 0.2 s. Ratio B/A is median of per-pair elapsed ratios (lower is better); 95% percentile confidence intervals use 10,000 fixed-seed bootstrap paired resamples. This is a host API timing experiment, not an isolated control-driver benchmark or a MATLAB comparison.

| Comparison | Workload | Paired median B/A | 95% CI | Paired p95 B/A | p95(B)/p95(A) |
| --- | --- | ---: | --- | ---: | ---: |
| C4→C5 | Nested | 1.028551 | 1.015904–1.046816 | 1.333629 | 1.243072 |
| C4→C5 | 64 calls | 1.036574 | 1.036009–1.038025 | 1.067988 | 1.043873 |
| C5→C5p | Nested | 0.982264 | 0.976136–0.985159 | 1.008008 | 0.990165 |
| C5→C5p | 64 calls | 0.982566 | 0.968905–0.986728 | 1.017385 | 0.903880 |

The candidate reused already-proved immutable frame-path metadata in three invocation-local slots. A hit reused the already successful immutable path proof while preserving current-node, occurrence, quote, continuation and admission checks. It did not cache numeric values or allocate a new heap graph. Actual path traversal counts dropped from 24 to 5 and from 416 to 96. Independent scoped correctness checks preserved all 1,447 old execution jobs and 20,061 actual scheduler events, including malformed pre-warmed positions and distinct occurrence quote identities.

**HOLD:** before any candidate measurements, the primary 64-call target was frozen at paired median B/A ≤0.97 and CI upper <1, with both workloads also required to meet median ≤1.02 and both p95 ratios ≤1.05. The measured 1.74% reduction in primary time is below the required 3%; other gates passed. We retain C5 and keep this optimization unmerged, with no selective reruns or changed cutoff. Full candidate release qualification was not begun. Future profiling can inform a distinct candidate; these measurements do not establish platform-wide acceleration.

## 中文说明

C5 的 Linux/Windows 八项 CI 已通过。为定位原统一调度开销，不扩写语言、不改变数值执行，独立验证一个候选优化：每次任务内三个定长槽，复用已验证的不可变帧路径元数据，按具体调用发生点区分报价。不缓存数值、不增加堆上的控制图、不跳过原发生点／报价／续点／准入守卫。

同一 Linux 主机、Rust 1.100.1 及相同发行配置，两个既有合成用例分别为三次嵌套调用（4 个数值核）和 64 次展开调用（零数值核、别名）。旧端预跑冻结每批 1,362／216 次执行。每用例 31 组随机平衡 AB/BA 成对批次、每进程 5 批热身、两个持久进程在同一 CPU 交替运行；所有实际耗时记录保留，正式对照的最短计时批次超过 0.2 秒。初次编译一次；计时包括原准入（包括源码重新解析及验证）、绑定、执行及结果释放；首次编译和进程启动不计时。B/A 为每对耗时比的中位数（越小越好）；固定种子进行 10,000 次配对自助抽样，获得 95% 区间。

| 对照 | 用例 | 配对耗时中位比 B/A | 95% 区间 | 配对 P95 | 两端 P95 比 |
| --- | --- | ---: | --- | ---: | ---: |
| C4→C5 | 嵌套 | 1.028551 | 1.015904–1.046816 | 1.333629 | 1.243072 |
| C4→C5 | 64 次调用 | 1.036574 | 1.036009–1.038025 | 1.067988 | 1.043873 |
| C5→C5p | 嵌套 | 0.982264 | 0.976136–0.985159 | 1.008008 | 0.990165 |
| C5→C5p | 64 次调用 | 0.982566 | 0.968905–0.986728 | 1.017385 | 0.903880 |

实际帧路径遍历数 24→5、416→96；专项独立验证的 1,447 项旧任务、20,061 个真实调度事件、暖缓存非法位置及不同调用报价身份均一致。候选性能虽有改善，**仍判 HOLD、不合入**：主用例预先冻结的门槛为中位比 ≤0.97 且区间上限 <1，两用例中位比≤1.02、两项 P95 比均≤1.05。主用例中位耗时降低约 1.74%，未达 3%；其余门槛均过。保留 C5 生产实现，不选择性重跑、不调整门槛；未启动候选完整发行验收。后续基于新诊断另立候选，不把该实测冒充通用数值速度或 MATLAB 对拍。
