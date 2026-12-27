# NV-A03e0a · Shared typed region execution (internal refactor)

This is a compatibility-preserving implementation step toward one
composable control engine, not a new language feature. The existing
branch, repeat, and function envelopes now call one private region
executor. It installs the already-admitted register bounds, invokes the
existing numeric VM once, observes the actual pre-binding live set, and
applies the ordered binds once to the private staged frame. A numeric
failure receives its global kernel-prefix offset at this boundary once.
The caller keeps its existing cancellation points and diagnostic/receipt
projection.

The register lifetime policy is explicit. The legacy branch path retains
ordered registers for predicate evaluation and the existing retained
receipt/host contract. Repeat and function frames drop region registers
before observing the post-bind live set. A shared host guard inspection
and actual unique backing union serve the sliding paths; legacy branch
inspection remains its existing policy. Only the staged session is
modified, and the enclosing transaction still discards it on failure.
No retained register history or partial return is exposed.

## Verification

The focused checks instrument actual helper entry, VM call, staged binding
phase and each actual insertion in test builds. They include empty and
alias-only regions, the two retention modes, before/after hook refusals,
late numeric failure and globally prefixed cancellation, selected branch
retention, zero/multiple iterations, nested call frames and failure
before the owner commits. The test counters are not public receipts and
do not exist in release builds. Existing public examples, legacy
diagnostics, plan IDs, resource quotes and formats are unchanged.

Reproduce:

```sh
cargo test --locked --offline --features runtime-foundation-experimental --lib runtime_a03e0a
cargo test --locked --offline --lib runtime_a03e0a
cargo run --locked --offline --example quality -- --full --no-bench
```

The old public validation scripts in the opt-in quality workflow remain
the wire-level regression checks. This step provides one common numeric
region boundary, not yet a common control graph or arbitrary composition.
Next: shared immutable source ownership, canonical source/IR correspondence
and then unified structured control graph/scheduler. No persisted or
externally executable IR, broader MATLAB compatibility, timing claims,
or change to the published RC.

## 中文说明

本阶段不新增语言功能，而是收口原有分支、循环、函数的数值区域执行。
统一入口只调用一次现有数值 VM，只在私有暂存帧执行一次顺序绑定；
数值故障的全局内核前缀只加一次。明确保留旧分支所需的寄存器快照与
循环、函数滑动释放策略的差异，原有错误、资源预算及公开收据保持一致。
专项测试直接观察实际调用与绑定次数、空区域、别名、取消、溢出回滚、
Weak 引用生命周期及分支保留结果的原子性。

这仍不是统一控制图或任意嵌套语言。后续先统一源码所有权与源码到 IR 的
语义对应，再统一调度；避免继续增加互不相干的执行器。公开 RC 不变，
不宣称 MATLAB 完整兼容或性能优势。
