# NV-A03e0c C5 · Bounded function-call scheduler migration

English · [中文说明](#中文说明)

This slice follows [C3 branch](NV-A03E0C-C3-BRANCH-SWITCH.md), [C4 repeat](NV-A03E0C-C4-REPEAT-SWITCH.md), and the [typed control roadmap](NV-A03E0C-CONTROL-GRAPH.md). All three **existing** structured routes now share the production control driver and numeric region executor. The opt-in typed host function API retains its present language profile, data types, resource limits and public result/error contract.

## Control and value ownership

- The private cursor uses at most three control frames (root plus two nested call frames). It borrows the original verified Plan, FrameQuote and occurrence-specific guards along the actual call-site path. Static definition/step IDs are distinct from dynamic preorder occurrence IDs. A repeated call to one definition can reuse the same Plan but must use its own original occurrence quote.
- Call, Return and root Finish are pure control nodes: they do not invoke the numeric VM. The same numeric-region hook handles real zero-kernel and nonzero-kernel regions with the existing Drop register policy. No expanded execution graph, second quote, numeric copy or runtime parser is introduced. The old recursive execution walk exists only as a test reference, never a production fallback.
- Call entry uses the old BeforeEnter → bind/alias → receipt → AfterEnter sequence. Only after success does the cursor push the child continuation. Return validates the actual child value while the frame is live, drops the frame, updates the parent binding and inclusive kernel receipt, and runs the old AfterReturn callback. Only successful return advances the logical cursor to the saved parent continuation.
- The fixed budgets follow the original profile: at most C=64 expanded call occurrences and R≤2C+1≤129 visited numeric regions. A successful run visits exactly R+2C+1≤258 nodes. Test-only scheduler observation records 3R+4C+2≤645 transitions, including a source-frame identity captured before stack transitions. It holds no numeric references and is absent from production builds.
- Original preflight, complete aggregate admission and compiler/control-witness checks occur before computation. The old error stages, source spans, kernel prefixes, partial receipts and cancellation behavior stay exact. Late cancellation after a physical enter/return or numeric receipt update cannot advance the logical cursor or publish any result. Pin checks and successful Commit precede publication.

## Independent evidence

The frozen public and held-out function corpus matched **244 observed jobs, 10,616 actual scheduler events and 493 normalized old records**. It exercised all 80 public cancellation ordinals, late errors, repeated nested call sites, unequal parent backing capacities, noncommuting argument order, resumed child/root numeric regions, signed zero, resource refusals, exact alias identity, the 64-call/129-region/645-event boundary and rejection of a 65th call. Original numerical RegionRun entry/completion and actual weak-reference lifetime observations remained separate from the new control trace. The entire preceding C3/C4 corpus (1,203 jobs, 9,445 scheduler events, 2,420 normalized old records) also remained exact, with no cross-route contamination. The independent scoped Rust overlay ran 25 tests successfully.

```sh
cargo test --locked --offline --features runtime-foundation-experimental --lib runtime_a03e0c_c -- --test-threads=1
cargo clippy --locked --offline --all-targets --features runtime-foundation-experimental -- -D warnings
cargo test --locked --offline --features runtime-foundation-experimental
cargo run --locked --offline --example quality -- --full --no-bench
```

Two separately constructed clean Linux builds passed **733 default and 782 opt-in runtime tests**, zero failures and two existing ignored tests each, 49/49 numerical acceptance checks and real offline Node/WASM verification. All seven release artifacts (three default and four opt-in) reproduced byte-for-byte between the builds; the default three remain identical to C4. All 17 frozen legacy release-command records, the protected host record and the maximum-size 131,072-byte branch source result are exact. Cross-platform CI is checked separately for this development commit.

An exploratory same-host, compile-once timing of the existing typed function API used three alternating old/new process pairs and 11 timed batches per process. Nested-call old/new median ratios were 0.944, 0.992, 0.967; the 64-expanded-call alias case was 0.969, 0.949, 0.968. These measurements include admission, binding and result drop; C5 is a correctness/architecture migration with a small observed overhead, not a speed optimization. Investigate this overhead before widening the profile; no MATLAB comparison was performed.

The next gate must separately specify and validate combined or nested structured control semantics. This migration is not arbitrary MATLAB-language execution, unrestricted recursion, JIT, general sparse linear algebra, or a performance superiority claim. The frozen RC release remains unchanged.

## 中文说明

C5 按照[分支迁移](NV-A03E0C-C3-BRANCH-SWITCH.md#中文说明)、[循环迁移](NV-A03E0C-C4-REPEAT-SWITCH.md#中文说明)和[统一控制架构](NV-A03E0C-CONTROL-GRAPH.zh-CN.md)，将原可选 Rust 宿主函数调用入口接入同一个生产控制调度器及数值区域执行器。不新增语法、类型、资源上限或公开结果／错误协议。

- **控制与数据分离**：固定最多三个控制帧（根帧及两层嵌套调用），沿实际调用位置借用原 Plan、FrameQuote 与发生点守卫。静态定义／步骤编号和动态调用编号明确区分。同一定义的多次调用可以共享计划，却必须使用各自的原始报价。
- **单一生产执行路径**：Call、Return、根 Finish 都不运行数值 VM；真实的零数值核区域仍由原 Drop 寿命执行器处理。不建立展开图、不重复报价、不复制数值、不增加运行时解析器；旧递归遍历仅保留为测试对照。
- **生命周期与事务**：保持原调用进入、绑定、收据、AfterEnter；成功后才推进逻辑子帧。返回时在子帧存活期间校验返回值，释放子帧，覆盖父绑定并保存包含内层调用的数值核计数，再执行原 AfterReturn；成功后才恢复父续点。迟发取消即使原物理帧或收据已变化，也不推进逻辑游标、不发布任何结果。保留预检、原资源合计报价、数值及控制凭据、引用核验、最终 Commit 顺序和原错误范围。
- **原有界规模**：展开调用 C≤64，数值区域 R≤2C+1≤129；成功访问 R+2C+1≤258 个调度节点。测试专用轨迹为 3R+4C+2≤645 条。轨迹不持有数值引用，生产构建无轨迹分配。

独立冻结公开和保留用例共 244 个实际函数任务、10,616 个真实调度事件、493 条旧记录完全一致。覆盖全部 80 个公开取消点、迟发错误、重复两层调用、父背板容量差异、非交换参数顺序、父子区段恢复、符号零、资源拒绝、别名身份以及 64 次调用／129 个数值区域／645 个调度事件上限和第 65 次拒绝。实际数值区域及弱引用释放独立核验。C3/C4 的 1,203 个任务、9,445 个旧调度事件及 2,420 条原记录也完全一致，无串路事件。独立专项 Rust 验证 25 项全部通过。

两次独立构建通过 Linux 默认 **733**、可选运行时 **782** 项测试，均零失败、两项既有忽略；49/49 数值验收及真实离线 Node/WASM 通过。七个发行工件（默认三个、可选四个）两次构建逐字节复现，默认三个与 C4 完全一致。旧 17 条发行命令、保留宿主记录与 131,072 字节最大分支源文件结果全部精确。该研发提交的跨平台 CI 另行检查。

同机编译一次的探索性计时，用旧／新交替的三对进程，每进程 11 个计时批次。嵌套调用旧／新中位耗时比为 0.944、0.992、0.967；64 次展开调用别名用例为 0.969、0.949、0.968。计时包含准入、绑定及结果释放，C5 是正确性及架构迁移，存在小幅实测开销，并非提速；扩大能力前应定位该开销。未与 MATLAB 对拍。

下一门禁才定义并验收混合或嵌套结构控制语义。本阶段不代表任意 MATLAB 语言、无限递归、JIT、通用稀疏线性代数或性能超越，已冻结 RC 发行不改变。
