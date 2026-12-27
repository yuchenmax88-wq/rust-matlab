# NV-A03e0c C1 · Static typed control projection (test-only)

English · [中文说明](#中文说明)

C1 follows the [E0c scheduler design](NV-A03E0C-CONTROL-GRAPH.md) and the test-only trusted-source comparator. It projects the already admitted v7 native branch, bounded repeat and function-call plans into a common structured test representation. The existing immutable numeric Plans and each original quote are borrowed; numeric values and source payloads are not copied or recompiled. The normal execution route is unchanged; this is not a new runtime, serialized graph format or public execution feature.

The projection has role-qualified block IDs, explicit typed input/output and ordered bindings, existing source spans, ordered successors, and per-region Retain/Drop. An existing empty numeric Plan is distinct from a pure control block. Function definition IDs and expanded call occurrences are separate: call site, actual/formal order, continuation and the original occurrence-specific region/capacity quote are exact. Loop MAX keeps its static body even at count zero; branch keeps both arms and exact join caps. Test-only wrappers call the existing actual/declared branch admission exactly once and retain its origin alongside the original quote; no production admission code is changed. Actual consumer case and declared preflight tags remain distinct. Retain here describes the numeric region's register retention, not a claim about optional enclosing host pending state.

The C1 checker validates structured metadata and borrowed per-role quote association without lowering or executing the VM. The original quote is anchored individually, not just by a total. Cross-graph trusted correspondence compares independently compiled requests field by field; a valid different program may pass its own structural checks yet mismatch the original request. An independently compiled equal-byte request is accepted even with its own source allocation. This is a test-only checker over already admitted old plans, not an external untrusted graph validator or authentication mechanism.

## Reproduction

From a clean checkout with the locked toolchain:

```sh
cargo test --locked --offline --lib --features runtime-foundation-experimental runtime_a03e0c_c1_ -- --nocapture --test-threads=1
cargo clippy --locked --offline --features runtime-foundation-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-foundation-experimental
cargo run --locked --offline --example quality -- --full --no-bench
```

The four public C1 tests exercise scalar branch (including signed zero, both paths and empty post), repeat MAX0/2 and count0/2, direct and nested call-only frames with ordered actual/formal bindings, and exact origin/quote/source association. They check original budget/IR/edge fields, independently compiled equivalent requests and lawful alternate requests; test-only malformed projections refuse without executing a region. The region estimate, source owner and admission origin are checked separately from aggregate arithmetic. Independent synthetic old-behavior and static checks additionally confirm old receipts, ordered metadata and input aliases exactly.

C2 (a shared step in tests), C3–C5 (separate production cutovers), C6 and C7 remain separate gated tasks. No new grammar, solver behavior, speed, larger resource limits, MATLAB equivalence, or release status is claimed by C1.

## 中文说明

C1 是[统一控制图及调度器规划](NV-A03E0C-CONTROL-GRAPH.zh-CN.md)的静态验证阶段。旧版 v7 原生分支、有界循环、函数调用计划通过同一套类型化控制投影表示，直接借用原始不可变数值计划及其逐区域报价，不复制数值数据、不重新编译、不调用数值 VM。生产执行路径保持不变，本阶段不是对外运行时或序列化格式。

投影明确区分已有的空数值区域与纯控制块；保留原源码位置、类型、输入和绑定顺序、控制角色、边顺序、寄存器保留与释放策略，以及旧循环上界、分支合流容量、函数调用实例、实参到形参的顺序和原返回位置。不同调用可共享同一个静态数值区域，但必须关联自身的原报价。仅测试构建中的独立封装分别调用一次原实际／声明准入并记录报价来源，不修改原生产准入逻辑。区域保留不等于宿主事务的外层待保留状态，后者下一阶段验证。

校验器直接检查逐角色原报价关联，不仅核对合计值；结构合法不等于对应可信请求。另独立编译的同源码请求允许具有不同源内存分配；合法但不同的请求只能通过自身结构检查，不得通过原请求逐字段比较。仅对已通过旧准入的内部测试投影提供验证，不是外部不可信图的解析器或认证机制。

上方复跑命令可执行四项公开测试：标量分支（两向、正负零、空后缀区段）、MAX0/2 循环、直接及嵌套调用帧、逐区域资源报价及来源归属。独立合成核验另确认旧报价、轨迹、别名及有序元数据保持。后续 C2–C7 必须逐段独立验收；本阶段不宣布新增语言语法、求解能力、规模上限、性能优势、MATLAB 等价或发行版本。
