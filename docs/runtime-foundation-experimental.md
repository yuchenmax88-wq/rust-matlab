# Experimental dense runtime / 实验性稠密运行时

This is an explicitly selected **development-source** frontend to the verified
register-plan prototype, not the default `calc`, the published RC binary, or
MATLAB-language compatibility. It creates a fresh session from one bounded
ASCII source file. There is no network access, external script evaluation,
workspace merge, implicit backend fallback, or foreign file import in this
profile.

这是明确启用的开发源码实验入口；不替换默认 `calc`、已发行 RC 或 MATLAB
兼容路径。每次由一个有界 ASCII 源文件创建独立会话，不隐式回退到旧解释器。

## Build and run / 构建与运行

With the supported Rust toolchain and source available locally:

```sh
cargo build --locked --offline --release --features runtime-foundation-experimental --bin ruat
./target/release/ruat runtime-experimental --profile ordinary-f64-v1 examples/runtime_ordinary.rscript --result P
```

The synthetic example computes `Y=[58 64;139 154]` and selects `P=Y(:)`.
The expected shape is `[4,1]`, column-major, with exact hexadecimal binary64
words `404d000000000000`, `4061600000000000`, `4050000000000000`,
`4063400000000000`. The example also exercises a column view and another
matrix multiplication. Select `Z` to inspect that result instead.

合成算例中，`P` 为列优先 4×1 向量 [58,139,64,154]；也可用
`--result Z` 选择列视图参与的第二次矩阵乘法。此算例是自编数据，不是
MATLAB 生成样本。

## Admitted semantics / 适用范围

- The feature exposes only the dense ordinary profile: finite real binary64
  rank-2 values, literals, names, supported indexing/column/flatten operations
  and explicit `gemm_f64(A,B)`. Sparse execution, arbitrary MATLAB syntax,
  user-defined functions, foreign runtime calls and file I/O inside scripts
  are not admitted. Unsupported operations are refusals, not fallbacks.
- A bounded source is at most 128 KiB. Existing typed value, work, payload
  and retained dense backing limits are enforced before execution; a view
  is not automatically a materialized or sparse-to-dense matrix.
- Ordinary GEMM uses separate binary64 multiplication and addition under
  round-to-nearest, ties-to-even and gradual underflow. Finite rounded
  results, including underflow to zero and finite rounded MAX, are allowed;
  nonfinite output refuses the transaction. Zero results are canonical +0
  for GEMM. The profile's absolute error model is conditional on this
  floating-point environment, not exact arithmetic, correct relative digits
  or proof of exact mathematical finite range. For a dot of k terms the
  declared conservative bound is |computed − exact| ≤ 4 k u Σ|aᵢbᵢ| + 4 k η,
  where u = 2⁻⁵³ and η = 2⁻¹⁰⁷⁵. Large cancellation may lose all relative
  digits; choose an appropriate separately certified path for workloads
  requiring that guarantee. Raw selected output bits are
  reported without decimal rounding.
- The CLI does not currently wire a cancellation signal or import a typed
  snapshot. Legacy `calc` and existing workspace/exchange formats keep
  their own semantics.

实验范围限于实数、有限 binary64 的二维稠密值，支持明确限定的索引、列视图、
展平及显式 `gemm_f64`。普通舍入允许有限近似及舍入到零，不宣称逐点认证
或精确数学范围；非有限输出整体拒绝。脚本中不支持任意 MATLAB 语法、稀疏
运算、文件 I/O、外部运行时或隐式类型转换。

## Native plan backing / 原生执行计划

See the [R6–R7 design and fixed synthetic benchmark](RUNTIME-NATIVE-PLAN.md).
Finite typed literals are shared by immutable plans and execution; the
verifier hashes their native raw bits independently. The one-shot allocation
receipt includes compilation literal backing as well as execution backing.

原生常量共享 backing，验证器独立核对原始位值；一键运行收据包括编译与执行。
详细架构、原性能失败和新候选实测见[完整记录](RUNTIME-NATIVE-PLAN.md)。

## Machine-readable result / 结果协议

Success writes one JSON record and exits 0; `status: "computed"` means
computation completed, not independently verified. Schema 1 identifies the
`dense-runtime-experimental` scope, `ordinary-f64-v1` profile, plan version 4
and source SHA-256. The selected `result` includes name, dtype, shape,
`order: "column-major"`, `encoding: "ieee754-binary64-hex-word"`, raw
little-endian SHA-256 and an array of lowercase 16-hex-digit binary64 words.
The `receipt` reports estimates and scoped storage/GEMM counters; these
are logical accounting of this execution, not measured RSS, hardware
memory traffic, CPU time, or a performance comparison.

Refusal exits 2 with a single JSON error record (schema, status, scope,
code, start, end, kernels_started). Source spans are zero-based half-open
byte offsets; 0..0 may represent a whole-request/unknown position. No
selected result is returned on error. A failed operating-system stdout
write cannot guarantee atomic stream delivery.

成功返回一个 JSON 记录并退出 0，表示已完成计算而非已通过独立验收；拒绝
返回一个结构化错误并退出 2，不输出部分计算结果。资源字段为该次运行的逻辑
计数与估算，不是实际峰值内存、硬件复制次数或速度实测。版本、平台及性能
资格必须由独立门禁另行确认。


## Opt-in COW plan v5 / 显式写时复制计划 v5

The original command remains plan version 4. Select `--plan cow-v1` to admit
one finite rank-2 F64 literal-index copy-on-write operation; an optional
`--resident-bytes N` can only lower retained numeric backing admission.
See [NV-A01-COW](NV-A01-COW.md) for inputs, copy receipts, refusals and
independent acceptance. General N-D writes, overlapping assignment, sparse
CLI, and persistent CLI sessions remain outside this slice.

原有调用仍选择计划 v4；显式 `--plan cow-v1` 才支持有限二维 F64 单点写时复制；
`--resident-bytes N` 只能降低保留数值 backing 准入。有关复制收据、原子拒绝与
独立验证见 [NV-A01-COW](NV-A01-COW.md)，不代表通用 N 维写入、重叠赋值、
稀疏 CLI 或持续会话。


## Opt-in sparse replay v6 / 显式稀疏重绑 v6

The independent experimental plan `--plan sparse-replay-v1` uses the same
compiler and VM with a typed two-input COO carrier, direct CSC and ordinary
SpMV. See [NV-A02-SPARSE](NV-A02-SPARSE.md) for the reproducible synthetic
fixtures, verified bounds and explicit refusals. It does not alter v4 or
v5 or introduce a new stable file format.

新入口复用同一编译与执行架构，支持受限原生稀疏类型、双输入重绑及逐位校验，
不改 v4/v5 或默认 `calc`；参见 [A02 实验契约](NV-A02-SPARSE.md#中文说明)。

## Opt-in structured branch v7 / 显式结构化分支 v7

`--plan branch-v1` compiles both typed regions of one finite-scalar
`if lt(...)/else/end` and runs only the selected region through the shared VM,
with all-region budget admission and atomic staged commit. See
[NV-A03-BRANCH](NV-A03-BRANCH.md) for public reproduction and scope.
This is not general language control flow or a new persistent file ABI.

显式 v7 入口让同一编译器和虚拟机支持单条受控条件分支；两臂静态核验和预算
计入，选中支执行，失败原子回滚。见 [A03 实验契约](NV-A03-BRANCH.md#中文说明)。

## Opt-in typed host replay / 显式强类型宿主重绑

The feature-gated Rust host API exposes opaque immutable value handles and
declared input descriptors, reuses the existing sparse and branch plans,
and composes one typed edge across two atomic cases without file
serialization or numeric payload copies. See [NV-A03B-HOST](NV-A03B-HOST.md)
for the bounded contract and reproducible example. The old CLI dialects
and default builds remain unchanged.

新增可选 Rust 宿主接口，通过声明输入规格、类型化句柄和共享执行计划，
把原生稀疏计算结果直接传入分支计划。双案例整体预检和原子提交。
见 [实验契约](NV-A03B-HOST.md#中文说明)；没有新文件格式或 CLI 方言。

## Opt-in bounded repeat / 显式有界循环

The host-only `repeat(N,MAX)` experimental control envelope reuses the
existing typed compiler and numeric VM. It checks the whole body at
compile/admission, rebinds a finite integer count, and stages one
transaction with bounded work and backing. Old generations are released
at region boundaries when not referenced by a live alias. See
[NV-A03C-REPEAT](NV-A03C-REPEAT.md). No new CLI dialect, persisted IR or
arbitrary MATLAB loop semantics.

可选 Rust 宿主有界循环复用同一编译器和数值执行 VM，带外部整数次数和
静态上界，零次也静态校验，按实际存活引用释放旧代数据，错误原子回滚。
见 [实验契约](NV-A03C-REPEAT.md#中文说明)。

## Opt-in native function call frames / 原生函数调用帧

Opaque `FunctionPlan` uses static calls, formal-only child frames, one typed
return and separately verified occurrence caps over the same numeric VM.
No source inlining, duplicate interpreter, recursive execution or persistent
IR. See [NV-A03D-FUNCTIONS](NV-A03D-FUNCTIONS.md).

原生函数使用同一编译器与 VM，形参作用域隔离，逐调用点容量准入、
真实帧释放及整体事务，见 [实验契约](NV-A03D-FUNCTIONS.md#中文说明)。

## Shared region execution / 共用数值区域执行

Branch, repeat and function adapters share one private numeric region
executor; explicit retained versus sliding register lifetimes preserve
old receipts. No new public route or grammar. See [NV-A03E0A](NV-A03E0A-REGION-EXECUTION.md).

分支、循环、函数的数值区域共用一次 VM 调用与私有绑定，详见
[架构记录](NV-A03E0A-REGION-EXECUTION.md#中文说明)。

## Shared immutable source payload / 共享不可变源码

Each compiled job uses one raw immutable source owner across static regions.
Old plan identity, bytes, spans, receipts and admission stay unchanged.
See [NV-A03E0B1](NV-A03E0B1-SOURCE-OWNERSHIP.md).

每次编译共用一份原始源码，见 [架构记录](NV-A03E0B1-SOURCE-OWNERSHIP.md#中文说明)。


## Original compiler-issued numeric witness / 编译器签发数值凭据

Each numeric region retains its original compiler-issued digest. After
the complete existing job preflight, executable entry points compare
the retained digest against the verified legacy seal before starting
kernels, even for inactive arms, zero-iteration loops and every static
function region. A composed job checks both plans before its producer
begins. Normal replay does not re-lower source. The comparison does not
authenticate authorship or accept persisted/untrusted executable IR.
[Design, boundaries and reproduction](NV-A03E0B2A-COMPILER-WITNESS.md).

每个静态数值区域保留首次签发的摘要；完成原有任务预检后，在计算核开始前
核验，包括未选分支、零次循环、所有静态函数区段及组合任务的两个计划。
此检查不新增任意源码语义证明、外部可执行 IR 导入或持久化功能。
[设计、边界及复跑](NV-A03E0B2A-COMPILER-WITNESS.md#中文说明)。


## Original outer control-envelope witness / 外层控制计划凭据

The branch, view, host, repeat and function envelopes preserve their
original compiler-issued checksums. Check only after existing full
admission and the numeric-region witnesses, including both hierarchies
of a composed job before its producer can execute. Whole valid
region replacements under a stale enclosing witness are rejected.
This does not authorize arbitrary source, externally supplied executable
IR or persisted plans. [Design and reproduction](NV-A03E0B2B1-CONTROL-WITNESS.md).

外层计划首次签发摘要；原任务预检与数值凭据检查结束后，在计算核启动前
核对。合法子区段被换到错误位置也能拒绝；完整新编译并拥有自己凭据的合法
程序仍可执行。正常重放不重新编译。
[设计与复跑](NV-A03E0B2B1-CONTROL-WITNESS.md#中文说明)。


## Trusted-source structural comparison (tests only) / 可信源码逐字段对照

A bounded test-only checker recompiles an independent trusted source
and compile request via the existing normal compiler and directly
compares the typed structure, literal raw bits and control metadata.
It compares structural differences before the digest metadata.
Neither candidate nor reference is evaluated during comparison.
This is not a compiler-correctness proof or external executable IR
interface, and the ordinary runtime never calls it.
[Design and reproduction](NV-A03E0B2B2-TRUSTED-SOURCE.md).

测试专用比较器依据独立提供的源码与请求生成参照 IR，逐项比较数据类型、
操作数、原始位及控制结构，最后才核对摘要；不执行任何计算核。
正常运行不会调用比较器。
[设计与复跑](NV-A03E0B2B2-TRUSTED-SOURCE.md#中文说明)。
