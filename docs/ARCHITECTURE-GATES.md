# Numveris — next-generation scientific computing architecture / 数理求真：新一代计算架构

**2026-12-28 scale architecture update / 规模架构更新：** [Hardware-adaptive resource and scale architecture](NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md) makes shared dynamic resource admission an immediate cross-cutting design gate, not a postponed HPC feature.

**Design target, updated 2026-12-26.** Numveris is an independent, offline-first scientific-computing and engineering platform, built around a Rust execution core. The long-term goal is to cover the documented engineering workflows of MATLAB, Simulink and Simscape and to outperform appropriate competing implementations where reproducible, equivalent-workload evidence supports that claim. These are research and engineering targets, not a statement of current feature parity or performance.

**架构目标（2026-12-26 更新）**：Numveris 要建设以 Rust 执行内核为基础、离线优先、可扩展、可复现的自主科学计算与工程仿真平台。长期目标是覆盖 MATLAB、Simulink、Simscape 的明确工程工作负载，并在等精度、等输入、等输出的真实对照中，尽可能取得更好的执行效率、资源效率与工程可用性。没有完成或验证的能力不得写成现成功能；并不以一门语言、测试数量或版本号代替能力。

## Why the foundation changes / 为什么调整底层优先级

The current public implementation is a real, bounded engine, not a general scientific language yet. In the existing core, [Numeric](../src/numeric.rs) represents finite dense real or split-complex matrices, [CSR](../src/sparse.rs) supports sparse operations through dedicated paths, and the [workspace parser](../src/workspace.rs) evaluates expressions directly. The model-expression and graph executors are valuable domain-specific assets. The default exchange profiles and optional adapters are intentionally limited; the published RC is not a complete MATLAB runtime.

当前已有真实的数值计算、工程数据、控制与物理仿真成果，但尚缺统一的一等值类型、通用编译和执行语言、大规模通用数值库。不能依靠增加孤立函数、格式特判或有限电路案例补齐架构。**先建立公共承重层，再扩展功能深度和覆盖面**；已经验收的矩阵、单位、数值诊断、版本化工程、共用物理装配和验证证据全部保留，逐步通过明确接口接入。

## Target architecture / 目标架构

```text
 Native language      MATLAB-syntax compatibility frontend (separate)
         \                           /
          Lexer / Parser -> source-spanned AST
                       |
         Typed IR, shape/type/effect and resource verification
                       |
          Transactional CPU VM / reusable execution plan
                       |
        Value + dense / sparse storage + explicit resource policy
                       |
   Auditable reference kernels <-> explicit optimized backend boundary
        |                     |                   |
 Numerical libraries     domain solvers       future AOT/JIT/SIMD/GPU
        +---------- common engineering project / result protocol -------+
            Independent exchange     Native desktop / CLI / offline WASM
```

This is an intended architecture, not a diagram of every implemented component today. A separately versioned exchange layer retains provenance and exact data representations; recognizing a carrier is different from executing its program. Physical MNA/DAE and graph scheduling remain domain executors using shared value/kernel contracts rather than being flattened into generic scripts.

目标架构以统一 Value、可验证类型/形状 IR、资源准入及事务式执行器为中心；原生语言和 MATLAB 兼容语法保留独立前端，避免兼容性影响核心语言设计。工程和文件映射带版本、单位、来源及明确诊断。图和物理系统保持适合其领域的调度、方程装配与求解语义，通过共同 Value 和内核接口复用能力。

## Implementation gates / 不得跳过的研发验收门槛

| Gate | Required proof |
| --- | --- |
| F1 — Value and storage / 统一值与存储 | Shapes and type tags independent of representation; exact dense/split complex/integer/logical raw bits; explicit CSR/CSC, checked logical dimensions and real storage budgets; no implicit densification or integer-to-float loss; explicit adapters preserving old workspaces. Test large logical sparse shapes without pretending stored-item count is a large solve. |
| F2 — Typed frontend and VM / 编译执行链 | Source-spanned lexer/AST, verified typed IR, immutable inputs and staged writes, plan reuse across independent data sets, explicit resource rejection before kernel invocation. One actual native script end-to-end, including indexing, real sparse construction and multiplication; old script/snapshot interfaces remain valid. Then bounded control flow, functions, frames, scope and MATLAB-language conformance developed distinctly. |
| F3 — General numerical backend / 通用数值后端 | Explicit dense/sparse backend and solver contracts, reference and optimized paths with identical declared semantics. Workload ladder: dense and sparse real/complex, full rank/rank-deficient/ill-conditioned, repeated factorization, least squares, eventually decomposition, eigen/SVD, optimization and domain toolboxes. Actual peak resources, residuals and independent truth on fixed cases; no hidden fallback. |
| F4 — Engineering closure / 通用工程闭环 | Shared equations and port/type/unit contracts with composable RLC, sources, nonlinear and event mechanisms; general sparse MNA/DAE and subsequent multiphysics only when supported by ran and recorded projects. Import → edit → compute → check → export → reopen; separate supported and explicitly rejected cases. |
| F5 — Interoperability / 语言、格式与生态 | Versioned carrier and semantic mapping, first-class typed/sparse MAT exchange with independent generated and authorized genuine files; optional bounded compressed/HDF5 paths separately audited. MATLAB frontend semantics, hierarchical models, toolbox/plugin protocols and desktop applications incrementally prove real projects; unknown remains unknown. |
| F6 — Performance and platform / 工程效率与平台 | Same hardware, input, precision, thread configuration and requested output; report cold/warm time, compile and execution separately, transfers, peak memory, numerical error and refusal behavior. Resource-limited scale ladders for dense, sparse, streaming data and mixed models; actual Linux/Windows/macOS artifacts independently validated. No generic speed claim from a microbenchmark, private cohort or source visit-count reduction. |

### Dependency and reference policy / 依赖与参考原则

- Keep a safe, local, reproducible Rust reference path. The current zero-external-dependency core is a valuable baseline, not a permanent constraint on every future module. Reviewed optional libraries may be introduced behind explicit backend interfaces with pinned versions, license/security review and independent numerical acceptance. A library's marketing benchmark is not Numveris evidence.
- 借鉴成熟的架构与算法，避免重复造轮子；不直接复制未授权代码、测试数据、符号或商业资源。不将第三方专有运行时作为计算或兼容性的自动回退。任何可选组件必须保持项目的离线可用性，并明确其许可证及适用边界。
- [RunMat compiler architecture](https://github.com/runmat-org/runmat/blob/main/docs/compiler/index.md) is a relevant design reference (syntax → semantic analysis → IR → execution). Review its [current license](https://github.com/runmat-org/runmat/blob/main/LICENSE.md), pin the exact version and check the applicable use grant before any code reuse. A design reference does not confer permission to combine source code with MIT.
- [faer](https://github.com/sarah-quinones/faer-rs) is one example of a Rust numerical-library reference/candidate to evaluate, not an adopted dependency or a performance claim. MathWorks' [MAT-file versions](https://www.mathworks.com/help/matlab/import_export/mat-file-versions.html) and execution/solver documentation define external interoperability and task references, not an implementation license.

The first priority is F1 and F2 as a runnable vertical slice, while preserving the existing solver and exchange work. Subsequent architecture decisions should be based on independent tests, explicit resource contracts, and genuine end-to-end use rather than copying the appearance of a competitor.

首要顺序是 F1 → F2 的最小真实执行闭环，并保持原工程内核可用；F3–F6 依代表性工程逐项并行深入，不再用版本编号驱动横向功能堆砌。目标是架构更现代、系统能力更强、资源效率更高；最终结论由独立可复跑证据决定。

See the [2026-12-27 detailed full-workflow architecture and engineering gates](NUMVERIS-ARCHITECTURE-AND-GATES.md) ([中文](NUMVERIS-ARCHITECTURE-AND-GATES.zh-CN.md)), [Replacement roadmap](REPLACEMENT-ROADMAP.md), [Capability coverage](MATLAB-COVERAGE.md), [reference projects](RUST-MATLAB-REFERENCES.md), and [current development evidence](POST_RC_DEVELOPMENT.md).

## Detailed engineering specification / 底层详细设计

### 1. Array ABI, ownership and type system / 数组与内存模型

- Separate logical semantics from storage. Define column-major logical traversal, 1-based indexing at the language boundary, checked zero-based internal offsets, and rank-N shapes. Record layout, offset and strides explicitly; a row-major backend is legal only with an adapter proven to preserve observable order.
- 数组头包含 dtype、rank、shape、stride、offset、layout、storage handle、单位及量类别；支持受检的负步长/零步长视图、空维、切片、转置、广播。只读视图与共享缓冲区实行 Arc/COW；写入前验证别名与唯一所有权，不允许为了输出 JSON/CSV 而搬运整个矩阵。仅在内核确需连续布局时显式物化并计入内存预算。
- Implement float64/float32, complex, signed/unsigned integers, logical and character data with explicit promotion, rounding, conversion and missing/nonfinite semantics. Then add strings, records/structs, cells, tables and heterogeneous values through separately tested schema contracts. Do not silently convert large integers to float or erase NaN/signed-zero raw bits on exchange.
- 稀疏矩阵是一等值，而非工作区内的 N×3 普通矩阵；CSR/CSC 支持已排序索引、规范化重复项、显式零策略及可检查的逻辑维数与 nnz。稠密与稀疏转换必须明确请求和预算。稀疏求解不允许以意外 densification 掩盖算法不足。
- F1 exit: bitwise data round-trip, column-major indexing/reshape including empty/reversed/transposed cases, aliasing/COW tests, scalar/broadcast promotion matrix, sparse multiplication without dense allocation. Measure allocation count, actual peak memory and copied bytes on views and mutations. Keep old workspace snapshots readable through versioned adapters.

### 2. Compiler and runtime / 语言前端和运行时

- Build a source-spanned lexer → AST → desugared HIR (symbol, type, shape, unit and effect information) → verified register IR/bytecode → VM. Separate parsing, binding, compilation, verification and execution, so a compiled plan can be reused across independent datasets. Introduce cache invalidation by dependency and input shape/type, not whole-workspace cloning.
- 原生语言保持自主；兼容前端单独记录 MATLAB 语义差分，包括冒号、索引赋值、隐式扩展、逻辑索引、矩阵与逐元素算子、控制流、作用域、脚本与函数文件、闭包、函数句柄、多返回值、异常、包、类和方法分派。按工程语料验收，不将能读取 .m 误写为能执行任意 .m。
- VM frames own locals and call/return state; define recursion, exception unwinding, cancellation, persistent/global effects and transactional publication. Verify register definitions, types, branch targets and resource effects before execution. Diagnostics carry stable code, severity, file/span and notes. Unknown shape/unit/effect gets checked at runtime, not assumed correct.
- 解释器先作为可验证语义基线；热点分析驱动后续融合、向量化与 AOT/JIT。Cranelift、MLIR 等是候选技术，不在语言尚未稳定前承诺采用。不固定 NaN-boxing、GC 或其他运行时策略，先通过实际内存和语义证据选择。
- F2 exit: independent language corpus covering positive, negative and boundary cases; same compiled plan on distinct inputs; loop, function and indexed mutation without full workspace cloning; failure/cancellation preserves precisely the specified committed state. Profile interpretation versus optional compiled execution with equal semantics.

### 3. Numerical dispatch and accuracy profiles / 数值执行后端及准确性分层

- Define a common backend contract for GEMM/GEMV, factorizations, sparse kernels, FFT, reductions and linear solves. Specify storage/layout, supported dtype, aliasing, scratch requirements, error behavior and reproducibility. Keep immutable factorization objects for repeated solves; expose residual, rank/conditioning and convergence diagnostics where applicable.
- Reference profile preserves the existing verified dyadic/exact arithmetic and reproducible kernels as an oracle. A verified standard floating-point profile uses suitable blocked, vectorized, parallel implementations; certified/reproducible profiles offer stronger stated guarantees when requested. Do not change the behavior of existing public scripts silently; migrate defaults only through an explicit versioned contract after acceptance. Unsupported accuracy mode is an error, not hidden substitution.
- 不把逐点精确认证强制进每条高性能路径，也不为了提速丢掉工程误差判断。普通双精度采用算法相关的误差/残差和稳定性门槛；可复现模式明确线程、归约次序与数学库；严格模式按需保留或实现区间/高精度认证，可选参考校核。高条件数、非有限值、溢出、下溢、近奇异和不收敛必须显式处理。
- Evaluate mature candidates: faer (Rust dense/sparse algebra), BLAS/LAPACK (optional native backend), RustFFT or pocketfft (general lengths), SuiteSparse-style sparse solvers, SUNDIALS or diffsol (ODE/DAE). Use design and independent measurement to decide whether to integrate or implement; no dependency adoption is asserted here. Maintain a license and supply-chain register per exact version and a safe API boundary for any audited FFI.
- 算法顺序：分块 GEMM 与矩阵向量 → LU/QR/Cholesky 可复用分解与条件估计 → SVD/eigen/Schur、秩亏最小二乘 → CSC/CSR 稀疏直接法、排序/预条件迭代 → 任意长度 FFT、卷积、插值、统计及优化。GPU 不是第一步：先稳定 CPU 后端与统一 IR，测量数据搬运与总时延后再扩展。
- F3 exit: same declared tolerance/residual on reference and optimized backends, exact where specified; numerical tests across scaling, singular/rank-deficient, complex, cancellation, ill-conditioned and sparse patterns. A fast backend must improve measured workload efficiency without bypassing numerical checks. Thread counts, dispatch choice and fallback are observable.

### 4. One domain execution architecture / 统一领域求解架构

- The existing common stamped assembly and Newton backend interface are useful starting points; legacy modes and experimental sparse paths still coexist. Consolidate by stable equation/solver contracts, not by adding a sixth specialized backend. A solver can support distinct algorithms without making each device a separate simulation engine.
- 保留带单位端口、信号图、工程数据库优势。连续与离散模型编译为共享状态、代数约束、残差 F(t,x,xdot,p)=0、质量矩阵与事件 IR。非因果物理端口定义势/流（电压/电流、温度/热流等），连接生成守恒关系；元件提供 residual/stamp/Jacobian/event，不要求编辑器知道电路特判。
- Shared integrator interfaces cover initialization (including consistent DAE state), trial step, error control, Newton/linear solves, accepted-step commit, interpolation, event localization/reinitialization, discrete rates and cancellation. Consolidate RK4 and other duplicate paths only after their old behavioral contracts are independently checked. Detect algebraic loops, structural singularity, inconsistent constraints and unsupported index with diagnostic evidence.
- 量纲推断在 HIR 与模型编译时统一：SI 基础维、可扩展命名维度及有理指数；量类别、绝对量/差量、仿射单位和显式换算与数值分开。动态未知信息仍在运行时验证；不把币种/信息量的换算误当作物理 SI 换算。
- F4 exit: composable multi-device circuit and closed-loop signal/physical graph under shared assembly and scheduling; independent transient and steady-state references, event and convergence histories, conservation residuals, explicit failed cases; persist/reopen parameters and results with source, applicable conditions, revision and review status. Scale to large sparse graphs only as measured.

### 5. Resource management, safety and scale / 动态资源治理

- Replace scattered fixed admission constants incrementally with explicit ResourcePolicy selected by host and job: live owned bytes, scratch, logical shape, stored nnz, operation/time/step budgets and cancellation. Checked arithmetic and fallible reservation occur before mutation or expensive kernels. Keep conservative old-profile limits until each replacement has passed; no unbounded allocation or unchecked multiplication.
- 规模目标采用实际执行阶梯：1e4 → 1e5 → 1e6 → 1e7 数据元素，分别测试流式读写/归约、稠密数组和稀疏运算；稠密阶数与稀疏未知量/nnz 独立报告。千万项 f64 仅数据约 80 MB，不等于能求解千万维稠密方程。预算、内存布局、算法复杂度及硬件带宽共同限制规模。
- A larger logical sparse shape with a few stored entries is not evidence that a large general system can be solved. Benchmark actual representative fill-in, multiple right-hand sides, repeated factorization, cancellation, peak RSS, and output cost. Add chunked/streaming and memory-mapped storage only with explicit consistency and portability contracts.
- F6 exit: published workload manifests, independent correctness gates, reproducible performance and memory results on comparable hardware, bounded refusal/rollback, and regression thresholds. No claim of unlimited scale or faster-than-MATLAB across all tasks.

### 6. External conformance, ecosystem and release / 独立对照与生态

- Build a versioned conformance inventory by task rather than counting functions: syntax/semantics, numerical kernels, file interchange, controls, circuit and multiphysics, toolboxes, desktop and automation. Each capability is supported with evidence, explicitly rejected, or unverified. The mature competitors serve as task references, not assertions of functional equivalence.
- 参考 GNU Octave 的语义与公开测试设计、NumPy 的数组 API、Julia 的运行时分层、Modelica/OpenModelica 的非因果方程编译。优先自行构造有出处的可复跑合成语料，独立调用 SciPy/Octave/ngspice，使用依法获授权的 MATLAB/Simulink 对照；第三方测试集的许可必须单独核验，不直接复制 GPL 或不明授权语料进 MIT 仓库。
- Independent oracles include analytic/high-precision references, backward and forward error, ULP where appropriate, cross-implementation comparisons and genuine engineering cases. Bit-exact is required for raw storage and designated certified/reproducible operations, not imposed indiscriminately on all floating-point algorithms. Tolerance and reference generation are frozen before measuring candidates.
- File exchange is separately versioned: typed dense/sparse MAT, compressed and HDF5 carriers after security/size checks, hierarchical model import with unmapped components and source diagnostics, round-trip before claiming support. MATLAB-language execution, Simulink models, MEX/foreign interfaces, toolbox APIs and cross-platform GUI each need separate admission; file recognition alone proves none of these.
- 产品仍离线优先，Rust 内核不依赖第三方专有计算服务。Windows/Linux/macOS 工作台及 WASM 能力依各平台实际验收；图形演示必须来自可运行构建。保留工程结果状态与可追溯参数数据库，未验证不等于通过。发布包需要 CI、构建哈希、版本化迁移与真实安装/启动证据；预发行不称正式版。

## Delivery order / 交付顺序与退出标准

| Milestone | Deliverable and mandatory exit evidence |
| --- | --- |
| P0 — Value + compiler prototype | F1/F2 slice: typed column-major values, first-class sparse object, span/typed IR, plan replay, atomic failure. Reference old scripts remain untouched. Prototype evidence is not public compatibility. |
| P1 — Common CPU execution | COW views + runtime control flow/functions + pluggable CPU backend. Complete representative native script → matrix/sparse solve → persistent project → report. Independent semantics and numerical comparisons; measured memory/copy cost. |
| P2 — Numerical generalization | General FFT lengths, reusable factorizations, stable dense/sparse solvers, explicit precision profiles and dynamic resource policy. Equal-workload speed/accuracy/memory ladder; no regression in old supported contracts. |
| P3 — General engineering | Shared MNA/DAE, graph and mixed-time schedule, nonlinear/event and physical network composition, reusable component registry. Real end-to-end circuit/control tasks with external reference, not one-off model variants. |
| P4 — Compatibility and platform | MATLAB syntax conformance, typed file exchange, hierarchical systems, toolboxes and plugin/foreign interfaces; maintained public evidence matrix, multiplatform native workbench, AOT/JIT or accelerators only where proven useful. |

P0–P4 express dependencies, not calendar promises or release numbers. Parallel investigation is welcome, but promotion follows gates. Preserve the previously published RC and its evidence as an immutable baseline while the new foundation is developed; migrate only reviewed, independently verified changes to the main line.

P0–P4 不等于版本编号或完成日期。首先补通用执行架构与数值后端，再纵向打通工程场景，最后按兼容语料与真实工作量扩展生态；每阶段有明确失败标准。以可复算的功能、规模、精度和效率证据判断进展，不以源码行数、测试数量或版本号宣称全面替代。
