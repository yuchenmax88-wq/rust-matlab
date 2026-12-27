# A01-02 · Native N-dimensional arrays in the shared typed runtime

[中文说明](#中文说明) · [Typed sparse runtime](NV-A02-02-MIXED-CSC.md) · [Architecture and gates](NUMVERIS-ARCHITECTURE-AND-GATES.md)

## Why this change

Previous rank-2 typed paths could safely carry dense matrices, column views,
and canonical CSC values, but their descriptor, guards, and arithmetic
admission were rank-2 specific. A general scientific-computing foundation
must preserve shape and physical ownership across array operations and
control boundaries, rather than flatten everything or invent a separate
interpreter for each numerical operation.

A01-02 uses the existing inline Shape (rank 1–8), finite F64 native Value
storage, immutable Handle, shared compiler and numeric VM, control graph,
and transactional ownership/capacity machinery. This is an explicitly
selected compatible development profile, not a change to the RC or old
wire protocols. The first scope is dense native F64 with positive nonempty
dimensions; the same generalized catalog and price reserve the CSC capability
for later integration. Existing v8 CSC and prior APIs remain independent
compatibility entries. No new dtype, COW indexed update, arbitrary source
syntax or sparse factorization is claimed.

## Array and layout contract

Column-major logical order; one-based public indices. Rank 1 is a native
array rank, not a scalar [1,1]. The metadata records rank, active axes,
logical length, physical parent's rank and axes, signed strides, offset,
and full physical allocated capacity. Unused inline fields are canonical
zeros. Immutable physical ownership is separate from the logical view
extent. Equal numerical content does not establish ownership identity.
An exact-capacity native Vec is adopted, not copied.

One typed ArrayTransform describes rank-preserving signed slice, axis
permutation, strict canonical reshape and explicit materialization. Slice
and permutation are metadata transformations, without implicit numerical
copy. Reshape requires equal logical count and the existing strict canonical
stride rule; a noncanonical view refuses instead of silently allocating.
A rank-2 contiguous span may be borrowed from a rank-N physical parent
after checked extent, ownership, layout and capacity validation. The native
ordinary rank-2 GEMM arithmetic remains shared with prior profiles.

The static interpreter boundary validates every raw rank, active shape,
logical product and transform padding before indexing or hashing; odd or
forged layouts must refuse before evaluation. The common parser permits
at most nine arguments only for this new profile, preserving the previous
four-argument limits and semantics. The immutable plan uses numeric v9,
identity profile 3, and a 64-field conservative logical resource quote.
The first 49 fields retain the common order, six reserved CSC fields are
zero in this dense-only profile, and nine array-specific fields cover
ingress/layout work, metadata reservation, transforms and materialization.
Prices are abstract bounded resource charges, not CPU cycles or whole
process memory.

## Static foundation verification (A01-02a)

A real compiler issued the public rank-3 mixed branch/repeat/function plan
with a 217-byte transcript, 695-byte request, 21,048-byte structural
encoding and 570-byte price encoding. All 64 fields agree with an independent
encoding and resource oracle. The conservative quote for full distinct
ingress F256 is B568 bytes, Wa286890, We921203, W1208093, P42520 bytes and
R0. No numerical result is produced by this build-only check.

Independent optimized checks covered eleven profiles (seven public and four
held-out): 704 price fields, 44 actual request/outer/price encoding streams,
77 numeric fingerprints, malformed shape/transform controls, and exact
legacy parser and static-only VM refusal. Nine previous binary artifacts
were rebuilt byte-for-byte, including the two A02-02 CSC examples; the
legacy raw command and numerical checks were preserved. The temporary
A-only candidate passed 833 tests, zero failures and two ignored. It was
kept as an internal implementation checkpoint, not released as an incomplete
product feature.

## Actual runtime qualification (A01-02b)

The opt-in feature is `runtime-mixed-array-experimental` (numeric v9).
The host accepts typed declared names and immutable native handles. Admission
validates each declared input name, scans the complete finite physical F64
backing once per name and records separately deduplicated physical ownership.
Every later region/edge/return/live cut checks rank-aware layout and owner
capacity; no implicit reread of whole numerical arrays.

The existing mixed graph and numeric VM support both branch arms, loop and
function boundaries under the same price and transaction model. Only the
selected branch runs. A slice or permutation changes metadata, retains the
owner, and does not allocate array words. Explicit materialization gathers
logical words in column-major order into one newly owned native buffer,
adopts that buffer, and charges the actual full allocation and copied bytes.
Rank-2 GEMM borrows an admissible contiguous span from the rank-N owner
without an input copy, using the existing ordinary F64 kernel. Noncanonical
reshape, negative-stride GEMM input, nonfinite values and arithmetic overflow
refuse rather than producing a false pass. Cooperative cancellation and late
failure leave the previous handles intact and the same plan reusable.

For the public three-iteration case: seven declared names and 32 physical
words scanned, ten metadata transforms, three materializations of eight
words each (192 bytes copied in total), and six native GEMM calls borrowing
432 input bytes and producing 120 output bytes. Peak live numeric backing
424 bytes, final backing 360 bytes; these are measured logical numeric
allocation capacities, not process RSS. The previous zero-iteration example
keeps the original 256-byte numerical roots and performs no materialization.

Independent optimized external and instrumented internal checks include:
20 complete jobs using twelve plans, 4 late refusals and clean same-plan
recoveries, 445 actual layout facts, 2,324 raw numerical words, 4,542
handle/backing identity pairs, and 780 public receipt fields. The internal
checks compare 203 actual intermediate layout observations and 1,261 raw
stage words, the real shared driver/VM instruction and census routes,
actual physical gather/adoption pointers, cancellation positions and malformed
metadata. These are synthetic qualification cases, not compatibility with
every MATLAB array or performance advantage.

Exact Linux qualification: 838 tests passed, zero failed, two intentionally
ignored; strict all-target Clippy and formatting passed. Both independent
optimized external and internal suites passed 5/5. The feature-off default
(733/0/2), earlier runtime (810/0/2), and CSC profile (827/0/2) gates all passed,
including 49 numerical acceptance checks and actual offline Node/WASM.
All nine protected artifacts were rebuilt byte for byte; the old raw CLI,
host and maximum-size fixtures were unchanged. With the new feature active,
prior CSC example stdout, C7c scale (302 raw word files) and native sparse
v6 (including 16 rejected inputs) passed. No change to the distributed RC.

### Reproduce on an offline Rust development machine

```sh
cargo test --locked --offline --features runtime-mixed-array-experimental
cargo clippy --locked --offline --features runtime-mixed-array-experimental --all-targets -- -D warnings
cargo build --locked --offline --release --features runtime-mixed-array-experimental --example typed_mixed_array_static --example typed_mixed_array
python -I -B validation/runtime-mixed-array-v1.py target/release/examples/typed_mixed_array_static target/release/examples/typed_mixed_array
```

On Windows, append `.exe` to each executable argument. The public Python
check reads actual optimized binaries and independently frozen public synthetic
expectations: all 64 static fields, four runtime jobs, all sixteen reported
Y words, and view/capacity/copy observations. The Rust suite includes larger
rank-1 and rank-8 cases, explicit alias and owner checks, exact caps and
transaction recovery. The public CI additionally runs the existing CSC
examples with the array feature enabled. Windows results for this change are
pending its own CI; Linux evidence is not a Windows test.

### Remaining architecture work

Dense v9 and CSC v8 still have separate explicitly negotiated profiles; unify
their admissible operators only after a shared-layout contract and independent
mixed dense/sparse verification. N-D general indexing/updates and additional
dtypes, sparse persistence, factorization reuse, general resource policies,
parallel execution and compatibility are subsequent tasks. Do not interpret
this slice as arbitrary array arithmetic, general MATLAB code execution,
unrestricted scaling, or a speed claim over MATLAB.

## 中文说明

Numveris 原有类型化运行时支持二维稠密、列视图和规范 CSC，但部分描述符、守卫和
数值准入仍固定二维。A01-02 要把 N 维数据、类型、实际物理拥有者和视图真正贯穿
同一个编译器、虚拟机、控制图和事务容量体系，不为不同秩或算子另建解释器。

新实验档位 profile3/v9 以列优先逻辑顺序、1～8 维非空有限 F64、不可变 Handle 为
第一步；秩1数组不同于 [1,1] 标量。元数据包含逻辑形状、父底层形状、有符号步幅、
偏移及实际全部底层容量。相同数值不等于相同物理拥有者。规范的有限原生 Vec
直接接管，非连续视图不隐式复制。切片、轴置换、严格重塑、显式物化统一用一类
类型化 IR 表达，二维原生 GEMM 继续复用既有实际数值核。

静态先验校验在哈希、索引前执行，避免伪造秩、尺寸积或填充导致 panic。新档位的
同一解析器最多9个参数，旧档位仍最多4个；64项资源价格为逻辑上界，不等同于
时钟周期或全进程 RSS。保留六项未来 CSC 价格字段，本次不承诺新档位已支持 CSC、
任意类型或完整 MATLAB 语义。

静态地基已实际独立验收：217 字节源码、695 字节请求、21,048 字节结构及570字节
价格，11 个独立计划、704 项价格字段、44 份真实编码流、77 个数值指纹完全相符。
A-only 临时实现 833 项通过、0失败、2忽略，9个旧编译制品逐字节一致，但未发布
任何只有静态能力的半成品。

A01-02b 已将静态设计接入真实的同一混合控制图与数值虚拟机：每个声明名称
完整校验一次底层有限值，物理拥有者按真实标识去重；后续只校验元数据与容量。
切片和置换零数值拷贝，显式物化才按列优先逻辑顺序收集到一个新底层并接管。
连续二维视图可直接借给原生普通 F64 GEMM，非规范重塑、负步幅 GEMM 输入、
非法元数据和数值溢出必须拒绝，失败或取消后同一计划可重用。

公开三轮样例实测：7 个声明名称、32 个底层字、10 次元数据变换、3 次显式物化
合计 192 字节；6 次原生 GEMM 借用 432 字节输入，输出 120 字节。实际数值
底层容量峰值 424 字节，最终 360 字节（不是操作系统整进程内存 RSS）。
独立优化版外部与内部验证覆盖 12 个计划、20 个完整任务、4 个晚期拒绝及恢复，
445 项实际布局、2324 个原始数值字、4542 组身份对照、780 项公开运行记录。
内部实际执行还验证 203 个中间布局、1261 个中间数值字、原生指针、内存接管、
同一调度器与 VM 的真实调用、取消位置、错误边界。

最终 Linux 门禁：838 项通过、0 失败、2 忽略，严格 Clippy/fmt 通过；
独立优化构建外部与内部验证各 5/5。关闭新特性后，默认 733/0/2、旧运行时
810/0/2、旧 CSC 827/0/2，49 项数值验收与实际离线 Node/WASM 通过。
9 项旧受保护构建制品逐字节一致，旧 CLI 原始输出、宿主与最大规模夹具精确复现；
启用新特性后旧 CSC 输出、C7c 规模（302 份原始字文件）、稀疏 v6（含 16 个
拒绝前缀）同样通过。已分发的 RC 不变。

按上方命令可在离线环境复跑 Linux；Windows 用对应 .exe 并等待实际 CI 结果。
本次不是完整 MATLAB 语言或全量 N 维工具箱、没有扩大旧档位能力或宣称性能领先。
后续优先统一稠密/稀疏算子契约、索引写入与更多 dtype、可复用分解、资源策略及
真实工程场景对照。
