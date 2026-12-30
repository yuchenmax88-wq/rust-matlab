# Native MNA shared mode evaluation (N1a)

**Current extension N1b:** Mode-qualified correction and the controller now use actual N1a evaluations via the same solver/iteration path. A/V physical row policy fields replace KCL/branch fields. See [current N1b scope](NV-NATIVE-MNA-MODE-CORRECTION.md); the historical N1a static-controller boundary and evidence below remain dated to that milestone.

**当前 N1b 扩展：**同一求解器/迭代器现接入真实 N1a 模式评价，A/V 物理行策略字段替换旧 KCL/支路字段，详见[当前 N1b 范围](NV-NATIVE-MNA-MODE-CORRECTION.md#中文说明)；以下 N1a 静态控制器边界及证据为历史验收。

[English](#scope) · [简体中文](#中文说明) · [Static controller boundary (D3c)](NV-NATIVE-MNA-CONTROLLER.md)

## Scope

N1a extends the typed native Rust host API under the existing `runtime-scalable-value-experimental` feature. A single authenticated device catalog, structural CSC and represented residual/Jacobian (F/J) evaluator serve Static, Initial, Backward Euler (BE) and variable-step BDF2 modes. This is an **equation evaluation** milestone, not a time-advancing transient solver. The D3c iterative correction/controller is still explicitly static-only and rejects nonstatic evaluation authority.

### Catalog and structure

Five native U64 topology words per device remain (tag, from, to, sense+, sense−). Ground is a terminal indexed by the number of nodes, not a vector element. Sense terminals are used by VCCS only; unused sense entries are U64::MAX. Packed finite F64 parameters are in source-record order:

| Tag | Device | Packed SI parameters |
| --- | --- | --- |
| 0 | R | positive resistance (Ω) |
| 1 | V | constant voltage (V) |
| 2 | I | constant current (A) |
| 3 | VCCS | transconductance (S) |
| 4 | C | positive capacitance (F), initial voltage (V) |
| 5 | L | positive inductance (H), initial current (A) |
| 6 | Shockley diode | positive saturation current (A), positive thermal voltage (V) |

All node voltages are followed by V/C/L branch currents in **original device-record order**, not kind-sorted order. The first branch index equals the ground terminal index but is an actual matrix row/column. `branch_kinds()` exposes an optional actual immutable U64 owner containing the corresponding branch tags; absence means there are no branch unknowns. The source descriptor reports separate storage, voltage-source and branch-unknown counts. Storage-bearing sources cannot be evaluated in Static mode. The legacy linear DC path remains restricted to its R/V/I/VCCS catalog subset.

The one reusable sealed structural CSC contains the union of supported mode contacts. A numerical evaluation reuses the structural owners when all numerical slots remain nonzero, or atomically publishes compact numerical coordinates after exact zero removal; uncertain cancellation is not treated as exact zero. No mode-specific alternate topology parser or dense matrix is required.

### Explicit modes and history

Use `JobBudgetV1::bind_native_mna_source_v1` and `compile_native_mna_structure_v1` before evaluating an arbitrary same-job pinned iterate with `evaluate_native_mna_mode_v1(&structure, &x, mode, &cancel)`. The existing `evaluate_native_mna_v1` delegates to Static. Public types live in `ruat::resource_context_v1::ledger_v1`.

- `NativeMnaEvaluationModeV1::Static`: no history, non-storage source only.
- `Initial`: no history; use the specified initial capacitor voltage and inductor current constraints.
- `BackwardEuler { h, previous }`: borrow the actual previous vector.
- `Bdf2 { h, previous_h, previous, older }`: borrow actual previous and older vectors.

The history buffers must authenticate against the same job/context and have the same unknown count as the iterate. They are immutable supplied inputs, **not** proof of previously accepted states, a time-line, or implicit integration success. Legal input aliases reuse owner identities; the receipt counts distinct input bytes. The mode descriptor preserves actual history owner IDs and raw coefficient bits.

Let v be terminal voltage (from minus to), i the directed branch current, and D(y) the represented storage derivative. BE uses (y−previous)/h via the shared binary64 difference and coefficient multiplication. For BDF2, with r=h/previous_h, the shared formula is D(y)=[an·(y−previous)+ap·(previous−older)]/h, where an=(1+2r)/(1+r), ap=−r²/(1+r). BDF2 uses compensated first differences and represented coefficient arithmetic. The admissible rounded ratio is 0.5..=1.5; equal steps take the exact ratio 1. Positive finite step sizes, finite positive reciprocal and non-erased required coefficients must pass typed checks.

| Residual row | Initial mode | BE/BDF2 |
| --- | --- | --- |
| Node KCL | current balance, A | current balance, A |
| Voltage branch | v−source voltage, V | same, V |
| Capacitor branch | v−initial voltage, V | i−C·D(v), A |
| Inductor branch | i−initial current, A | v−L·D(i), V |

`row_unit(row)` returns the row's actual `Ampere` or `Volt` unit (or None outside the valid range); static node and voltage-branch rows retain A and V respectively. J differentiates the represented device formulation using the shared coefficient a0=an/h (BE an=1). Device parameters and histories are held fixed during this evaluation.

### Represented arithmetic and resource receipts

The residual F and nonnegative `residual_sum_error()` describe the **sum of primary rounded device stamps**. The error bound is for stamp accumulation, not total device-law rounding error, physical residual/energy error, solution accuracy, derivative truncation error or convergence. The shared implicit stamp path can conservatively refuse exceptional signed-tail arithmetic even where its primary stamp remains finite. A separate typed `canonical_csc` check remains available; it is not silently bundled into evaluation.

BE/BDF2 coefficient evaluation has its own actual prepaid receipt, separate from main numerical evaluation work. Invalid raw h/previous_h is refused at Coefficient with zero work after binding/shape validation. Valid coefficient calculation uses one shared constructor: BE 8 credits, raw-equal BDF2 16, unequal BDF2 24. After successful coefficient sealing, later errors preserve that sealed receipt separately in `NativeMnaModeEvaluationErrorV1`; they do not invent completed main evaluation charges. Publication commits actual F/error/J owners together with any necessary compact CSC owners. The resource ledger accounts logical bytes and work, not physical RSS or CPU-time.

### Current verification boundary

Linux R2 debug independent V passed 18 actual mode cases (70 residual rows) plus 23 domain/refusal controls; R passed ten actual resource/authority groups, including original interleaved branch order, genuine histories, alias accounting, coefficient and storage cancellation boundaries, and static consumer refusal. Linux debug and optimized public scale: 100,000 electrical nodes plus 100,000 C/L branch unknowns, one shared structural CSC (300,000 structural entries), 200,000 Initial or 300,000 BE/BDF2 numerical entries. All represented residuals, sum-error bounds, Jacobian entries, physical row units, genuine immutable history IDs and exact tracked cleanup matched independent dyadic equations. Tracked numeric resident peak 39,200,016 bytes and ingress 10,400,000 bytes; not physical RSS or performance. Full default 1,176/0/25, four-feature 1,214/0/25, 49/49 acceptance, strict default/union/no-default Clippy and actual offline WASM/Node passed. Eleven optimized scoped groups and five independent mathematical scores passed; N1a 18 debug/optimized and prior D1a46/D2 14/N0c16/D3c16+29 trial raw records byte-identical; prior 117 state/105 plan raw records identical, prior 100,003-node nonsymmetric DC maximum absolute error 3.55e−15. D3c standard and opt-in CI both green; this commit's remote CI pending. No time-stepping, generic DAE, accepted-state lineage, adaptive control, universal convergence or MATLAB performance/equivalence is claimed.

## 中文说明

N1a 扩展已有 `runtime-scalable-value-experimental` 特性下原生 Rust 宿主接口：统一认证 R/V/I/VCCS/C/L/二极管目录、结构 CSC 并集，以及 Static/Initial/后向欧拉（BE）/变步长 BDF2 共用的表示残差/雅可比评价路径。**这是方程评价底座，而非完整瞬态求解器。** D3c 迭代器仍仅接受静态评价，明确拒绝非静态权限。

### 器件、支路与结构

每元件仍用五个 U64 字（标签、from、to、sense+、sense−）。节点从零开始，接地为节点数对应的端子而非向量项；仅 VCCS 使用控制端子，其他 sense 项均为 U64::MAX。按源记录顺序紧密打包有限 F64 SI 参数：

| 标签 | 元件 | SI 参数 |
| --- | --- | --- |
| 0 | 电阻 | 正电阻值（Ω） |
| 1 | 独立电压源 | 恒定电压（V） |
| 2 | 独立电流源 | 恒定电流（A） |
| 3 | VCCS | 跨导（S） |
| 4 | 电容 | 正电容值（F）、初始电压（V） |
| 5 | 电感 | 正电感值（H）、初始电流（A） |
| 6 | Shockley 二极管 | 正饱和电流（A）、正热电压（V） |

未知量先为节点电压，后为 V/C/L 按**原始记录顺序**排列的支路电流，而非按种类重新排序。首个支路索引即便等于接地端子索引，仍是真实矩阵行列。结构可选的 `branch_kinds()` 实际 U64 不可变所有者记录各支路标签；无支路时该所有者不存在。描述符分别记录储能器件数、电压源数和支路未知量总数。Static 模式拒绝含储能元件的源；此前线性 DC 路径继续限制在 R/V/I/VCCS 子集。

各模式共用结构 CSC 并集；全结构槽数值仍非零时复用真实坐标所有者，精确零抵消时原子发布紧凑数值坐标，不能确认的零抵消拒绝。无需按模式另建解析器或稠密矩阵。

### 历史、模式与方程单位

调用 `bind_native_mna_source_v1` 和 `compile_native_mna_structure_v1`，再以 `evaluate_native_mna_mode_v1(&structure, &x, mode, &cancel)` 对同任务真实固定迭代向量作评价。原 `evaluate_native_mna_v1` 委托 Static。模式为 `Static`、`Initial`、`BackwardEuler { h, previous }`、`Bdf2 { h, previous_h, previous, older }`。历史向量必须真实认证同任务/上下文和未知量长度，借用期间不可变；输入合法别名按真实所有者去重统计。历史是调用方提供的任意向量，**不等于已接受前步、经过验证的时间轨迹或成功积分。**

令 v 为端电压（from−to），i 为方向支路电流。BE 以共享 binary64 差值乘倒数实现 D(y)=(y−previous)/h；BDF2 的 r=h/previous_h，an=(1+2r)/(1+r)，ap=−r²/(1+r)，D(y)=[an·(y−previous)+ap·(previous−older)]/h，实际共用补偿一阶差值与表示系数算术。舍入后步长比只能在 0.5 至 1.5（含）内；相同步长比为精确 1。步长与倒数正且有限，必要系数不得溢出或消失。

| 残差行 | Initial | BE/BDF2 |
| --- | --- | --- |
| 节点 KCL | 电流平衡，A | 电流平衡，A |
| 电压源支路 | v−源电压，V | 同左，V |
| 电容支路 | v−初始电压，V | i−C·D(v)，A |
| 电感支路 | i−初始电流，A | v−L·D(i)，V |

`row_unit(row)` 返回实际 Ampere/Volt（越界为 None）；静态节点/电压支路仍分别 A/V。J 依共享表示器件公式及 a0=an/h（BE an=1）求导，评价期间参数和历史固定；收据包含实际历史所有者 ID 与原始系数位模式。

### 真实误差与资源

F 和非负 `residual_sum_error()` 是**主舍入器件戳的累加误差**，不认证完整器件物理公式的舍入误差、物理残差/能量、解、离散截断误差或收敛。原共享隐式路径可能因不用作主戳的尾项算术异常而保守拒绝；不声称所有有限主戳必成功。另行付费 `canonical_csc` 检查不隐含在此评价中。

绑定与形状验证后，非法原始步长在 Coefficient 阶段零工作拒绝。合法系数实际独立预付：BE 8，相同原始位 BDF2 16，不同 BDF2 24；成功封口后若后续失败，`NativeMnaModeEvaluationErrorV1` 仍分别保留实际系数收据与主评价错误。评价成功原子提交 F/error/J 及必要紧凑坐标；失败不发布部分结果。资源账目为逻辑工作和字节，不等于实际 RSS 或 CPU 耗时。

### 当前验收边界

R2 Linux debug 独立 V18 真实模式用例（70 残差行）、23 域/拒绝控制通过，实际 R10 组资源/权限检查通过，涵盖支路原始交错顺序、真实历史、所有者别名、系数及储能取消边界、静态消费者拒绝。公开十万电气节点+十万 C/L 支路未知量（共二十万未知量），同一结构 CSC 30万非零，Initial 数值20万、BE/BDF2 30万，debug/O3 全量独立 dyadic 残差、累加误差、雅可比、A/V 行单位、真实历史与释放通过；跟踪数值峰值39,200,016字节，入口10,400,000字节，不是实际 RSS 或耗时指标。完整默认1176/0/25、四项扩展1214/0/25、49/49验收、严格默认/扩展/无默认Clippy及实际离线WASM/Node通过；独立优化11类、五套数学评分均通过，N1a 18及既有D1a46/D2 14/N0c16/D3c16+29试步原始记录逐字节一致，旧117状态/105计划一致、100003节点非对称DC最大绝对误差3.55e−15。D3c 远端双绿，本次远端待验。不宣称时间推进、通用 DAE、接受态历史认证、自适应控制、普适收敛或 MATLAB 性能/对等。
