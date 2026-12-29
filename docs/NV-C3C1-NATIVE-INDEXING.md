# Native one-based indexed reads (C3c1)

English | [中文](#中文)

The native compiler, typed VM and resource ledger now support static one-based
indexed reads of real F64 values. This extends the same default calc, REPL and
Workbench route without an old evaluator or implicit full-source copy.

```text
A=[1,2,3;4,5,6];
B=A(:,2);
C=A(end:-2:1);
D=A(1,2:3);
```

A single selector indexes the column-major logical stream. Scalars return
shape [1,1]; colon and ranges return [L,1], even for a row input. Multiple
selectors must equal the actual source rank, preserving singleton axes.
Selectors are exact positive decimal integers or standalone `end`, full
colon, inclusive ranges with optional exact signed integer step; empty
directional ranges are permitted, but explicit zero and zero step are
rejected. No dynamic index expression, masks, indexed assignment, growth or
deletion is introduced here.

Affine selections preserve the same actual tracked backing owner and layout.
Non-affine linear selections gather only selected lanes into one canonical
owner, with actual capacity and paid work checked. The gather tariff is
(source rank + 3) times selected words, with bounded direct chunks, no
unpaid read and no intermediate full-source copy. A view has no numerical
allocation or arithmetic work. Logical JSON and direct REPL `:get` can read a
noncanonical view without copying it; they charge actual address/read work,
with representation/transport limits independent of numerical capacity.
For explicit noncanonical file output, materialize first via `nd_materialize`
until direct strided file export is qualified.

Independent Linux optimized acceptance: 90 fresh cases and three persistent
sessions/17 records; eight actual resource groups, including 20 exact fresh
cases with resource boundaries, nine gather and twelve presentation
cancellation cuts, actual alias/owner/read traces and capacity top-up. A
conservative compile-time repeat owner bound is distinguished from measured
live owner usage; this is not automatic physical RAM detection. The full
offline quality gate (including actual WASM/Node) passed. Public smoke:

```sh
cargo build --locked --offline --release --bin ruat
python3 -I -B validation/native-indexing/public-smoke.py target/release/ruat
```

This is a scoped source checkpoint. It is not a claim of complete MATLAB
indexing parity or a stable release.

## 中文

C3c1 将静态一基索引接入同一原生编译器、VM 和真实资源账本。支持列主序
线性、与实际秩一致的多轴读取、`end`、冒号、正负步长及空范围。单个范围
返回列向量，多轴保留单例维度。仿射选择共享原数组所有者，非仿射才直接聚集
所选元素到一个真实新所有者，不全量复制输入。逻辑 JSON / REPL `:get`
直接读取视图，文件导出非连续视图暂需显式 `nd_materialize`。
90 个独立单次用例、3 会话17记录、8 组实际资源测试含21个真实取消切点通过，
完整离线门禁通过。索引赋值、动态索引及直接非连续文件流式输出为后续阶段。
