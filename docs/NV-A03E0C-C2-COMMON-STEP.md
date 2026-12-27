# NV-A03e0c C2 · Common structured step (test-only)

English · [中文说明](#中文说明)

C2 follows the [scheduler design](NV-A03E0C-CONTROL-GRAPH.md) and the [C1 static projection](NV-A03E0C-C1-STATIC-PROJECTION.md). It establishes the first executable common control step in test builds. The only admitted route is the existing native branch; the production branch, repeat and function dispatch paths remain unchanged.

## Execution contract

- One private cursor carries the current block, role obligation, explicit root frame, visit mask and chosen arm. The branch admits exactly one definition and four static blocks; a successful job visits pre, one selected arm and post, at most three regions. An existing empty numeric Plan still executes; the cold arm does not.
- Existing Entry, admission, all numeric witnesses (including the cold arm), outer witness and enclosing witness run in their original order. A test-only C1 projection borrows the already obtained quote. The step dispatches each existing numeric region through the same `Execution.region` and the original shared numeric executor. There is no second numeric evaluation, no recompilation, no shadow VM inside the candidate and no fallback.
- Predicate evaluation uses the admitted slots and old strict scalar comparison; the cursor follows its checked typed True/False edge. The selected arm must pass the existing join-capacity boundary before taking the Jump edge. Finish requires the complete visit obligation and the original BeforeCommit check.
- The pre-register bank is explicitly dropped after the predicate. Without an enclosing retention sink, selected and post banks remain live through the commit boundary. With a sink, handles enter private pending storage in the original duplicate-preserving order; capacity is reserved and pending handles appended before publishing the staged bindings. Failure discards the stage and does not change caller bindings, pinned aliases or the retention sink.
- Metadata-only transitions record actual dispatch, completion, edge traversal and successful finish. A success contains nine transitions; no transition owns numerical data. Invalid cursor state, context or obligations are test-only internal refusals, not new public diagnostics.

## Reproduction and validation

```sh
cargo test --locked --offline --lib --features runtime-foundation-experimental runtime_a03e0c_c2_public -- --nocapture --test-threads=1
cargo clippy --locked --offline --features runtime-foundation-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-foundation-experimental
cargo run --locked --offline --example quality -- --full --no-bench
```

The two in-tree public tests exercise 8 successful jobs, each of 192 legacy cancellation ordinals, 6 one-short admission boundaries and invalid cursor states. They compare distinct old and candidate transactions, exact receipts, callbacks and diagnostics, underlying region execution counts, bit patterns, ordered retained handles and alias classes. Independent synthetic checks additionally observed 487 jobs and 1,994 actual transition events across public, held-out and older regression fixtures; the 978 normalized old-behavior records matched exactly. They checked actual region entry and completion, global kernel prefixes, weak-reference lifetime, resource failures, cancellation and atomic rollback.

The Linux full gate contains 733 default and 775 opt-in runtime tests (zero failures, two existing ignored tests each), 49/49 numerical acceptance checks and the actual offline Node/WASM checks. The seven existing default and opt-in release artifacts (two CLI builds, three examples, HTML and WASM) remain byte-identical to C1; the frozen 17 public executable records and old protected host and maximum-source cases also match exactly.

C2 only qualifies the test-build branch common step. C3 is the next, separately gated production branch migration; repeat and function migration, arbitrary mixed control flow, public graph interchange, larger resource limits, new grammar, performance and stable release claims remain outside this result.

## 中文说明

C2 根据[统一调度技术规划](NV-A03E0C-CONTROL-GRAPH.zh-CN.md)与 [C1 静态类型化投影](NV-A03E0C-C1-STATIC-PROJECTION.md#中文说明)，在测试构建中首次实际执行通用控制步进。目前只接入旧原生分支，正常生产的分支、有界循环、函数路径不变。

- **统一调度**：一个私有游标携带当前块、角色义务、显式根帧、访问集合与已选分支。四个静态块只实际访问前置、选中分支、后置三个区域；空数值区域照旧实际执行，冷分支不执行。
- **不改变旧准入顺序**：入口、原报价、全部数值区域凭据（含冷分支）、外层及上层凭据保持顺序；借用同一次原实际报价。每区段仅调用一次原数值执行边界，不重新降低源码、重复绑定、运行影子 VM 或回退旧执行器。
- **控制边与事务**：通过旧数值寄存器执行严格小于比较，游标沿类型化真／假边转移；已选区段必须通过原合流容量检查再跳向后置区段。只有全部访问义务与原提交前检查完成才提交。
- **生命周期**：前置银行按原探针顺序释放；无外层保留目标时，选中和后置寄存器存活至提交边界。有保留目标时按原顺序包括重复引用暂存，先为目标预留容量并追加，再发布工作区；失败不改变原工作区、别名或保留目标。
- **证据**：记录实际分派、完成、控制边与成功结束，成功为九个事件；记录不持有数值引用。错误游标、上下文、控制义务只在测试中拒绝，不新增生产诊断。

上方复跑命令执行两项公开测试，覆盖 8 个成功任务、192 个原取消点、6 个仅差一个单位的资源拒绝及非法游标状态。新旧独立事务的完整收据、实际区域执行计数、原诊断、数值位及引用别名保持。独立合成验证另覆盖 487 个实际任务、1,994 个真实调度事件；978 条旧行为规范化记录逐字一致，检查逐区段实际进入／完成、全局数值核前缀、弱引用寿命、资源、取消及原子回滚。

Linux 全量门禁包含默认 733、运行时功能 775 项测试，均零失败、两项既有忽略；49/49 独立数值验收及真实离线 Node/WASM 检查通过。七件原默认与可选功能发行工件（两个 CLI、三个示例、HTML 与 WASM）逐字节保持 C1；冻结的 17 条公开可执行输出及旧宿主、最大有效源码用例均精确保持。

本阶段仅为测试构建的分支通用步进。C3 才单独迁移生产分支，仍需独立门禁；循环、函数、任意混合控制流、外部图格式、新语法、规模、速度和正式发行不在此阶段结论中。
