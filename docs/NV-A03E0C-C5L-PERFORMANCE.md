# C5L · One live-capacity accounting performance trial (HOLD)

English · [中文说明](#中文说明)

After C5p's separately documented HOLD, this independent experiment addressed an earlier shared Repeat/Functions helper in the published C5 engine. It did not contain the unmerged C5p change. The old helper copies the fixed ledger's owning references, creates a temporary owning reference for every visited candidate, and retains another owning reference to each new distinct backing during one live-capacity census. C5L used borrowed references in discovery order, an inline array for the first eight newly found backings, and a lazy borrowed spill for subsequent entries. It kept the original same-object/full-dense-backing relation, fixed byte sum, capacity check before checked addition, error priority and lifetime policy. It neither changed numeric payloads nor claimed process RSS savings.

## Actual structural and correctness results

| Existing workload | Old live censuses | Old outer reference clone operations | Ordered comparisons | Novel additions | Candidate censuses that used spill |
| --- | ---: | ---: | ---: | ---: | ---: |
| Nested functions | 13 | 132 | 162 | 16 | 0 |
| 64 calls / 129 numeric regions, shared scalar | 387 | 2,057 | 1,670 | 0 | 0 |
| Repeat, 3 iterations | 10 | 102 | 147 | 10 | 0 |
| One function, 10 newly generated scalar values | 5 | 59 | 124 | 22 | 2 |

The old source-level outer clone counts came from actual instrumented census visits, copied fixed-ledger lengths and successfully appended owning references. The candidate removed those outer owning sites, not the existing capacity helper's internal transient backing references. The counts are not numeric copying or allocator timings. Independent scoped verification matched 808 old semantic records, including different column offsets on one parent backing, equal-valued distinct owners, sparse identity, spill, late layout/overflow order and weak-reference release. All 1,447 prior actual execution jobs and 20,061 observed scheduler events remained exact.

## Frozen paired measurement and decision

Both versions were compiled with the same Rust 1.100.1 release profile on one Linux host, reusing each plan in a persistent process. Time includes existing admission (including source revalidation and reparsing), binding, execution and result drop; initial compile and process startup are outside the timed interval. Old-only pilot froze respectively 1,239, 58, 2,116 and 1,743 executions per timed batch. Each workload had 31 balanced randomized AB/BA pairs, five warmup batches per process, and alternating execution pinned to the same CPU. All measurements were retained and all timed comparison batches exceeded 0.2 seconds. B/A is median per-pair elapsed ratio (lower is better); 95% intervals use 10,000 fixed-seed paired bootstrap resamples.

| Workload | Paired median B/A | 95% CI | Paired p95 B/A | p95(B)/p95(A) |
| --- | ---: | --- | ---: | ---: |
| Nested | 1.000542 | 0.996403–1.007754 | 1.030978 | 1.007754 |
| 64 calls (primary) | 1.002951 | 1.001010–1.011644 | 1.061945 | 1.060470 |
| Repeat 3 | 0.994902 | 0.989407–0.997366 | 1.066593 | 1.008105 |
| 10 novel | 1.009878 | 1.004626–1.014312 | 1.027900 | 1.012337 |

**HOLD, no candidate merge.** Before implementation, the primary paired median target was ≤0.97 with CI upper <1; all four workloads also required median ≤1.02 and both p95 ratios ≤1.05. The primary measured median and confidence interval, both primary p95 ratios and repeat paired p95 missed these thresholds. Structural clone removal did not provide the required API-level speedup. We retain the verified C5 production helper, do not selectively rerun or lower the gate, and continue the separate test-only mixed-control foundation work. The experiment is not a general numerical or MATLAB performance comparison. The RC is unchanged.

## 中文说明

C5L 是继 C5p 之后独立开展的旧 C5 共享内存统计辅助函数试验，不包含未合入的 C5p 缓存。旧辅助函数每次统计复制固定账本的拥有式引用，对每个候选创建临时引用，对新增独立 backing 再保留一个引用。候选使用按原发现顺序的借用引用，前 8 个新增独立 backing 用定长数组，超过后才使用借用式动态容器，保持原同对象／同稠密背板去重、原固定容量、容量检查先于溢出检查、错误顺序及引用寿命。

实际源码操作统计见上表：64 次调用的 387 次统计原需 2,057 次外层引用克隆，候选消除这些临时拥有式引用；仍保留原容量函数内部的临时引用。该证据不是数值复制、进程内存或分配器性能测量。独立专项 808 条语义记录一致，包括同背板不同偏移、等值不同所有者、稀疏身份、超过八个新增 backing、迟发容量／溢出错误和弱引用释放。原 1,447 个任务及 20,061 个实际调度事件一致。

同机 Rust 1.100.1 相同发行配置。既有可复用计划 API 的原准入（包含源码重新解析和验证）、绑定、执行及结果释放均计时；首次编译和进程启动不计。四个用例预跑冻结每批 1,239／58／2,116／1,743 次执行；31 组随机平衡交替配对、每进程 5 批热身、同 CPU，全部记录保留。正式对照批次均超 0.2 秒，B/A 越小越好；固定种子 10,000 次配对自助抽样区间。实测比值及区间见上表。

**HOLD，不合入候选。** 预先冻结主用例中位耗时比 ≤0.97、区间上限 <1；四用例中位比≤1.02、两项 P95 比均≤1.05。主用例时长比实测 1.002951，区间上限也超 1，主用例两项 P95 以及循环的配对 P95 未达标。消除引用操作并未带来要求的 API 整体收益；保留已验证 C5 生产实现，不降门槛、不选择性重测，继续独立的测试级混合控制基础工作。不代表通用数值计算性能或 MATLAB 对照，RC 不改变。
