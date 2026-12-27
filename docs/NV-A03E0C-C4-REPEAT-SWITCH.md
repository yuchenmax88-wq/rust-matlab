# NV-A03e0c C4 · Bounded repeat scheduler migration

English · [中文说明](#中文说明)

C4 follows the [typed control architecture](NV-A03E0C-CONTROL-GRAPH.md) and the [C3 native branch migration](NV-A03E0C-C3-BRANCH-SWITCH.md). The existing opt-in typed-host repeat route now uses the same production control driver as native branches. This is a migration of an existing bounded profile, not additional language syntax or support for nested/mixed loops, function calls or new resource limits.

## Execution and resource contract

- The compact four-block view has numeric pre, pure control head, numeric body and numeric post. It borrows the original verified Plan and closed per-region quote; the head has neither Plan nor quote and never invokes the numerical VM. Real zero-kernel or input-only regions remain numeric regions. Roles and ordered edges come from the same typed directory used by the test-only C1 rich projection. Numeric quote ordinals are pre 0, body 1, post 2, distinct from block IDs 0, 2, 3.
- One fixed bounded root cursor chooses the body/exit edge using the already validated, frozen ingress count, and follows one latch for each successfully completed body. For count n at the existing MAX≤64 limit, a successful job visits exactly 2n+3 control/numeric nodes, calls n+2 numeric regions, visits head n+1 times and completes n latches. No loop expansion, duplicated scheduler, extra graph allocation, numeric copy or alternative executor is introduced.
- Existing entry, limits, plan verification, closed carry caps, input binding, one count read between the old count probes, fixed ledger and aggregate B/W/P quote based on MAX (even for count zero), all numeric witnesses and the outer witness retain their order. The body uses the same admitted closed quote for each iteration.
- The existing numerical region runner is unchanged: Drop register lifetime, peak/live backing accounting, once-only binding, kernel prefixes, and old boundary probes remain. The body receipt increments completed iterations **before** its RegionBoundary probe. An old boundary cancellation can therefore report completed=i while the cursor never advances the latch. Latch progression only occurs after the region hook returns successfully. Pin checks and the old final commit precede publication; legacy repeat errors retain stage, iteration, completed count, source span and global kernel prefix.
- The original full repeat walker is kept as a test-only oracle, never a production fallback. Actual scheduler observation is compiled only for test builds, separate from actual numerical RegionRun observations. Dispatch means an attempted scheduler node; e.g. an old RegionEntry cancellation records a dispatch attempt but no numerical-region entry. A successful job has 5n+8 transition records (328 at MAX64). This bounded metadata trace holds no numerical references and does not allocate in the production route.

## Independent verification

The frozen old repeat corpus (public and held-out), run on the actual production host entry before and after migration, matched **461 observed jobs, 5,797 scheduler events and 932 normalized old records**. It includes all ordinal cancellations of multiple count values, signed zero, MAX0 and MAX64, closed view/backing capacity growth, frozen count despite an alias mutation, pins, static cold-region checks, late numeric failure, resource admission and clean rollback. Actual numerical-region entry/completion and binding counts were compared separately from scheduler attempts. Previously qualified C3 branch and host tests also matched the 742 observed jobs, 3,648 actual transitions and 1,488 records exactly, without any repeat dispatch in those cases.

```sh
cargo test --locked --offline --features runtime-foundation-experimental --lib runtime_a03e0c_c -- --test-threads=1
cargo clippy --locked --offline --features runtime-foundation-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-foundation-experimental
cargo run --locked --offline --example quality -- --full --no-bench
```

Two separate Linux full builds passed 733 default and 779 opt-in runtime tests, each with zero failures and two existing ignored tests, 49/49 numerical acceptance and actual offline Node/WASM checks. All three default artifacts remain byte-identical to C3. All four opt-in executables reproduced exactly between C4 builds, and the old 17 raw outputs plus protected host and maximum-source results remain exact.

The next separate gate is C5 (function calls). This slice neither claims full MATLAB compatibility nor changes the immutable RC release. Any performance comparisons remain scoped to measured workloads, not a platform-wide superiority statement.

## 中文说明

C4 根据[统一控制结构规划](NV-A03E0C-CONTROL-GRAPH.zh-CN.md)及 [C3 原生分支迁移](NV-A03E0C-C3-BRANCH-SWITCH.md#中文说明)，将既有可选实验运行时的有界循环入口接入与分支相同的生产调度器。不新增语法、不开放嵌套或混合循环、函数调用或更大资源上限。

- **单一执行循环**：四个类型化块为前置、纯控制循环头、循环体、后置。循环头不持有数值计划或报价、不运行数值 VM；真实空数值区段仍执行。三个数值区段的报价序号为 0、1、2，与块号 0、2、3 明确区分。C1 测试投影和生产轻量借用视图共享控制目录。
- **有界调度与静态资源**：利用原准入后唯一一次读取的循环次数。成功的 n 次循环严格访问 2n+3 个控制／数值节点、n+2 个数值区段、n+1 次循环头及 n 次成功回边。保留声明 MAX≤64；即便 n=0，仍按 MAX 做原静态报价及冷区域凭据检查。没有展开循环或新建第二套执行器。
- **原资源与取消语义**：保持入口、限制、计划校验及闭合容量、绑定、次数读取前后探针、固定账本与按 MAX 的 B/W/P、数值及外层凭据顺序。沿用原数值区域执行器的 Drop 寄存器释放、峰值/存活量及一次绑定。特别是循环体先完成旧收据计数，再执行 RegionBoundary 取消；若此时取消，原错误仍显示已完成第 i 次，但游标不推进回边。最终检查引用并通过原 Commit 后发布，失败完全回滚；保留原错误阶段、迭代号、完成数、源码范围及数值核前缀。
- **真实证据分开记录**：调度 Dispatch 表示实际尝试执行节点，不等于已进入数值 VM。RegionEntry 取消有尝试事件但无数值执行；RegionBoundary 取消可能已有数值完成但没有成功调度完成或回边。成功共 5n+8 个事件，MAX64 为 328 个。轨迹仅测试构建启用，生产不增加控制图或轨迹堆分配、不复制数值；旧整套循环保留为测试对照，生产不调用。

独立冻结的旧公开／保留循环用例在实际生产入口重跑，461 个任务、5,797 个真实调度事件及 932 条规范化旧记录完全一致，包含逐次取消、正负零、MAX0/64、视图闭合容量、次数别名修改、引用、冷区域检查、迟发数值失败、资源拒绝及完整回滚。实际数值进入／完成与绑定独立于调度尝试核验。C3 旧分支及组合宿主的 742 个任务、3,648 个事件、1,488 条原记录也完全一致，没有串入循环调度。

两次独立 Linux 全量构建均通过默认 733、可选运行时 779 项测试（零失败、两项既有忽略）、49/49 数值验收及真实离线 Node/WASM。三个默认发行工件与 C3 逐字节一致，四个功能版可执行工件在两次 C4 构建间完全复现，旧 17 条原始输出、宿主及最大源码结果保持精确。

下一阶段 C5 才单独迁移函数调用。此处不宣称完整 MATLAB 兼容、全面性能优势或改变已冻结 RC 发行。性能仅以实际同环境具体工作负载为依据。
