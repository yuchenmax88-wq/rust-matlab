# NV-A03e0c C3 · Native branch scheduler migration

English · [中文说明](#中文说明)

C3 follows the [typed-control architecture plan](NV-A03E0C-CONTROL-GRAPH.md) and the independently checked [C2 common step](NV-A03E0C-C2-COMMON-STEP.md). This slice **switches the existing opt-in native branch route to the shared control driver**. The default product build, language profile, file formats, numerical kernels, capacity limits and v1.0.0-rc.1 release remain unchanged. Repeat and function execution are not switched here.

## What changed

- The existing branch CLI/API, standalone typed host stage and pair consumer reach the same production `execute_native_retaining_enclosed` entry. Its original entry cancellation, actual admission, numeric witnesses (including the cold arm), branch outer witness and optional enclosing witness remain in the same order.
- A compact immutable directory of four typed control blocks borrows the original Plan and Admission. The common driver uses a fixed root-frame stack, visit mask and role obligations. Only pre, the selected arm and post run, each through the existing numeric region executor. No C1 materialized graph, source/value copy, additional quote, second evaluator or recompiled plan enters production.
- The original strict scalar predicate reads the existing pre-bank operands. Typed edges select the branch; an old join-capacity boundary precedes post. Register lifetimes, optional retention ordering (including repeated aliases), old probe ordinals, numerical kernel prefix and stage transaction are preserved. No new public error category, runtime trace allocation or fallback is introduced. Private impossible control faults fail the stage without publication and are separately observed in tests.
- C1's test-only rich graph now attaches to the same typed directory and can drive the same engine in an independent transaction. The old complete branch walker is retained only as a feature-test reference, never as a production alternative. Actual test-enabled scheduler tracing is bounded and disabled in the release build.

## Independent acceptance

Before implementation, old actual branch, host single-stage and paired-job behavior was frozen from C2. The candidate invokes the real production entry in unchanged independent fixtures. Across direct and host routes, 742 observed jobs and 3,648 actual driver events preserve 1,488 normalized old records exactly. The host test census includes every one of 84 pair and 56 standalone public compute cancellation callbacks, 14 serialization cancellations, resource refusals and separate retained-input/late-failure cases. These counts describe validation coverage of the existing bounded route, not new supported numerical functions or arbitrary programs.

The in-tree tests reproduce the C2 comparisons against the frozen test reference, then compare a test-only C1 projection with the actual compact production view, including exact Plan/quote references for all four regions, real shared driver execution, receipts and ordered transitions.

```sh
cargo test --locked --offline --features runtime-foundation-experimental --lib runtime_a03e0c_c -- --test-threads=1
cargo clippy --locked --offline --features runtime-foundation-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-foundation-experimental
cargo run --locked --offline --example quality -- --full --no-bench
```

Two separate Linux full builds passed 733 default and 776 opt-in runtime tests, each with zero failures and two existing ignored tests, 49/49 numerical acceptance and the actual offline Node/WASM checks. All three default artifacts are byte-identical to C2. All four changed opt-in release executables reproduced byte-for-byte between the two C3 builds; the old 17 raw executable records, protected host receipt and maximum-source record remained exact.

C4 (repeat), C5 (function calls) and mixed control flow remain separately gated. No MATLAB equivalence, larger supported resource limits, performance superiority or stable release is claimed from this branch-only migration.

## 中文说明

C3 依据[统一控制图技术规划](NV-A03E0C-CONTROL-GRAPH.zh-CN.md)与 [C2 共用步进](NV-A03E0C-C2-COMMON-STEP.md#中文说明)，**将既有可选实验运行时的原生分支正式接入共用调度器**。默认产品构建、语法、文件、数值核、现有容量与 v1.0.0-rc.1 发行不变；本阶段不切换循环及函数。

- **同一生产入口**：原 CLI/API、独立宿主阶段及双案例消费者进入同一个分支执行入口。保留入口取消、实际准入、全部数值凭据（含冷分支）、原分支和可选上层凭据的顺序。
- **轻量借用控制视图**：四个类型化控制块借用原计划与原报价；单一游标持有固定根帧、访问集合与角色义务，仅运行前置、实际选中分支、后置三个数值区段。仍用原共享数值区域执行器；不把 C1 复杂测试图、复制数据、重新报价、重新降低或第二个数值执行器带入生产。
- **控制语义及事务保持**：使用原前置寄存器严格比较，沿类型化边转移，保留实际合流容量检查、寄存器寿命、原有保留目标（含重复别名）、取消序号及全局数值核前缀。失败不发布，不新增公开错误类别、运行时轨迹分配或旧路径回退；不可能的内部不变量失效在测试中有单独观察记录。
- **复用而非双实现**：测试专用 C1 丰富投影与生产紧凑视图共享同一控制目录及执行器，可在独立事务中验证。旧完整分支遍历器只保留为功能测试裁判，生产不会调用。

实施前冻结 C2 原生分支、单宿主阶段、双案例及序列化行为。候选使用未改动的独立样例直接调用实际生产入口；742 项被观察任务、3,648 个真实调度事件、1,488 条规范化旧行为记录完全一致。公开宿主对照覆盖 84 个双案例与 56 个单阶段计算取消点、14 个序列化取消点、资源边界，以及另行保留的引用与迟发错误场景。这是针对现有有界分支入口的验证深度，不是扩大语法、数值函数及模型支持范围。

两次独立 Linux 全量构建均通过默认 733、可选运行时 776 项测试（零失败、两项既有忽略）、49/49 数值对照及真实离线 Node/WASM 检查。三个默认发行工件与 C2 逐字节一致；四个已变更的功能版发行可执行工件在两个 C3 构建中逐字节复现，旧 17 条可执行原始记录、宿主及最大源码执行记录保持精确。

上方命令复跑公开测试：新旧隔离事务对照、C1 与紧凑视图四区段原计划／报价引用身份、共用实际驱动器及完整收据、转移等。C4 循环、C5 函数及混合控制结构仍须分别验收。本阶段不以此宣布 MATLAB 等价、提高资源上限、全面速度优势或正式发行。
