# Native MNA iterative controller (D3c)

**Current extension N1b:** Mode-qualified correction and the controller now use actual N1a evaluations via the same solver/iteration path. A/V physical row policy fields replace KCL/branch fields. See [current N1b scope](NV-NATIVE-MNA-MODE-CORRECTION.md); the historical D3c static-controller boundary and evidence below remain dated to that milestone.

**当前 N1b 扩展：**同一求解器/迭代器现接入真实 N1a 模式评价，A/V 物理行策略字段替换旧 KCL/支路字段，详见[当前 N1b 范围](NV-NATIVE-MNA-MODE-CORRECTION.md#中文说明)；以下 D3c 静态控制器边界及证据为历史验收。

[English](#scope) · [简体中文](#中文说明) · [D3b direction lease](NV-NATIVE-MNA-DIRECTION-LEASE.md) · [D2 represented merit](NV-NATIVE-MNA-DAMPED-TRIAL.md)

## Scope

D3c is the first public bounded iterative controller built on the same authenticated native static MNA source, structural CSC, authored residual/Jacobian evaluator, audited GMRES correction and retained-direction candidate application. It admits the existing supported static R/V/I/VCCS and ordinary Shockley diode devices, not an arbitrary nonlinear device/model, general DAE or universal Newton convergence guarantee.

The controller requires an explicitly quoted/created resource context and its exclusive mutable permit:
```rust
let quote = quote_native_mna_nonlinear_context_v1(request, slots)?;
let (ctx, mut permit) =
    create_native_mna_nonlinear_context_v1(request, slots, &cancel)?;
let job = ctx.open_job(limits, &cancel)?;
// Import the genuine native source and iterate, bind/compile/evaluate first.
let outcome = job.solve_native_mna_v1(&mut permit, &evaluation, gmres, policy, &cancel)?;
```
The permit is bound to the actual context, not a numeric context ID, and an unrelated context's permit refuses. The dedicated metadata shell is quoted from the actual retained and simultaneous controller/core roles; ordinary existing context constructors remain available for their original paths. The evaluation and original iterate remain immutable and caller-owned.

`NativeMnaNonlinearPolicyV1` requires all fields: `tolerance: NativeMnaCorrectionToleranceV1` (finite nonnegative A/V absolute residual limits); `scales: NativeMnaMeritScaleV1` (finite strictly positive A/V merit scales); `initial_damping`, `minimum_damping` (0 < minimum ≤ initial ≤ 1); `max_accepted_iterations` and `max_backtracks_per_direction` (u64; zero intentionally permits no accepted correction or no additional trial respectively). The separate existing `GmresPolicyV1` remains explicit.

## Actual controller semantics

1. Authenticate the real initial evaluation, validate policy and check all its represented residual upper bounds against the unit-specific absolute tolerance. If already within, return `InitialWithinRepresentedTolerance` with the original owner ID, no newly allocated iterate and no issued direction/trial. The initial check happens even if the accepted-iteration budget is zero.
2. Otherwise, within the accepted-iteration limit, solve one undamped direction from that current state's actual F/J through the existing shared GMRES and original represented center-equation audit. One direction is retained for all its damping trials.
3. Start at the explicitly selected initial damping λ. Form an actual x+λδ using the shared direction lease, scale/add and real reevaluation. One decision scans real old/new residual intervals; first test final represented A/V tolerance. If it passes, return the actual candidate and `WithinRepresentedTolerance` result. Otherwise use the D2 exact dyadic ratio comparison of old/new unit-group merit bounds. Strictly lower new upper merit than old lower merit permits continuation. Move the candidate and its real evaluation parts into the current state, release the direction and start a new direction from the new state. Continuation is not final success.
4. A completed `MeritNotDecreased` or `MeritUncertain` discards that candidate and parts. The next trial reuses the **same original current state and the same audited delta**, with λ = max(minimum, previous×0.5), only if it is strictly smaller and allowed by the backtrack limit. No second GMRES merely to reduce λ. A new accepted state resets damping to the initial value for its new direction. The controller does not backtrack on unrelated arithmetic, solver, resource, cancellation or evaluation failures: those are terminal typed failures.

The criterion concerns represented F and the stamp-summation error bound. Exact merit-ratio comparison avoids overflow/underflow of intermediate quotients; it does not certify the ordinary device formula's full error, uniqueness, rank, global convergence or a complete physical-law solution.

## Actual resources and receipts

Explicit resource budget, owner/pin slots and machine representability still govern admission; no arbitrary fixed educational node count is introduced. Real numeric owners are retained only for their actual lifetimes. Current-state Parts, retained direction, trial candidate and trial evaluation are distinct actual roles, with final cleanup before returning only the accepted iterate. On failure, including iteration/backtrack/damping exhaustion, no intermediate candidate or privately accepted state escapes. The original evaluation is unchanged and all actual incurred work remains charged. No output history of vectors is accumulated by the controller.

`NativeMnaNonlinearReceiptV1` records source/structure IDs, initial/final iterate IDs, policy, six issued/completed/accepted/rejected counts, disjoint stage work, the actual initial check, optional final decision and final evaluation descriptor. Initial/policy/direction/trial/decision checks have explicit paid stages (policy 128; initial 16 per row; direction scheduling 64; trial scheduling 128; combined decision 40 per row +128 classification). Nested actual solve, scale/add and reevaluation receipts contribute their authorized prepaid work; no invented second solver fee. A typed `NativeMnaNonlinearErrorV1` retains actual stage, completed counts, work, initial check/last completed decision when available and the actual nested cause or limit. Partial failure work belongs to the nested cause where not yet recorded as completed. The logical ledger is not wall-clock time or measured process RSS.

## Public example

```sh
cargo test --locked --offline --release --lib native_mna_nonlinear_public_scope_smoke -- --test-threads=1
```

The public source smoke uses a one-node R=1 Ω and directed I=−2 A circuit, x=0 V, tolerance 0.5 A and initial damping 0.5. It expects two actual directions/accepted trials returning x=1.5 V within represented tolerance, scale work 8 and add work 14; original x remains 0 V and the actual returned candidate releases correctly. A separate x=2 V input is already within tolerance: zero issued directions/trials and original owner ID retained. These are public smoke expectations, verified in the full/default and optimized detached gates below.

**Verified Linux R2 evidence:** independent mathematical V 16 cases / 29 actual trial rows, debug and optimized raw records byte-identical; independent resource R 8 groups passed, including real capacity boundaries, genuine permit/context mismatch, competing work, stage cancellation and nonretroactive seal. Public 100,000-node mixed R/diode/I (300,000 devices, 400,000 packed parameters) with one actual direction and two trials: full damping rejects, half damping reaches a represented residual upper/lower 3.6824939607034732 A, accepts continuation but honestly returns IterationLimit. Actual controller work 318,304,368 credits; tracked numeric resident peak 30,400,008 bytes; payload 16,000,000 bytes. Debug and optimized agree. A genuine coupled two-node R/diode network reaches represented tolerance and the re-evaluated initial state then needs zero directions. Full default quality 1,174/0/25, four-feature union 1,212/0/25, 49/49 acceptance, strict default/union/no-default Clippy and actual offline WASM/Node passed. Optimized independent 33 current/prior scoped filters and four mathematical scores passed; prior D2/D1a/N0c 14/46/16 raw records and 117 transient state/105 plan records byte-identical; three prior 100k scales and 100,003-node non-symmetric DC (maximum absolute error 3.55e−15) passed. D3b standard and opt-in CI both green; this commit remote CI pending. No MATLAB comparison, universal convergence or formal release claim.

## 中文说明

D3c 是首个公开的有界原生迭代控制器，共用已认证静态 MNA 源、结构 CSC、真实元件 F/J、审计 GMRES 修正及已保留方向候选应用；覆盖已支持的静态 R/V/I/VCCS 与普通 Shockley 二极管，不代表任意非线性器件、通用 DAE 或普适收敛。

先用 `quote_native_mna_nonlinear_context_v1` 和 `create_native_mna_nonlinear_context_v1` 显式报价/创建专用资源上下文及独占可变 permit，打开任务、导入真实源和迭代、绑定/编译/评价；调用 `job.solve_native_mna_v1(&mut permit, &evaluation, gmres, policy, &cancel)`。permit 绑定真实上下文身份，非整数 ID；外部上下文 permit 拒绝。元数据报价依实际同时存活角色，既有普通上下文接口不变。

`NativeMnaNonlinearPolicyV1` 显式给出 A/V 绝对容差（有限非负）、A/V merit 尺度（有限严格正）、初始与最小阻尼（0<minimum≤initial≤1）、最多接受迭代数及每方向最多回退数（u64，可为0）；另显式指定既有 GMRES 策略。

1. 认证初始评价和策略，真实逐行检查初始残差向上界，已满足容差则 `InitialWithinRepresentedTolerance`，保留原所有者 ID，不分配新迭代、不发出方向/试步；即使最大迭代数为零也会先检查初值。
2. 在接受迭代限额内，用同一真实 F/J 生成并审计未阻尼 GMRES 方向。所有当前方向试步保留同一个 δ，从同一个当前 x 开始；共享真实缩放、加法及候选重评价。
3. 每次真实决策首先检查最终表示 A/V 容差，通过则返回实际候选及 `WithinRepresentedTolerance`；否则复用 D2 精确 dyadic 比值比较，新 merit 上界严格低于旧下界才允许继续。继续接受时将真实候选及其评价 Parts 一同移动成当前状态，释放原方向，再生成新方向并重置初始阻尼。接受继续不代表最终成功。
4. 完成的 `MeritNotDecreased` 或 `MeritUncertain` 丢弃候选及评价，若回退限额允许，以 max(最小阻尼,前一阻尼×0.5) 严格减小阻尼后用同一当前 x 与同一 δ 重试，不为缩小阻尼再次 GMRES。算术、求解器、资源、取消、评价等其他失败是终止类型错误，不自动回退。

真实资源准入、所有者/pin 槽及机器表示仍限制实际规模，无人为固定小节点数上限。按真实生命周期保留当前状态、方向与试步评价及候选；最终只返回满足表示容差的新迭代。失败（迭代数、回退数或阻尼耗尽等）不返回部分候选或中间接受状态，原输入不变，已付费用仍扣除；控制器不累积所有历史向量。

真实收据列源、结构、初/终迭代所有者 ID、策略、六个已发出/完成/接受/拒绝计数、分阶段付费、初始检查及终态评价描述符/决策。策略128、初始每行16、方向调度64、试步调度128、联合判据每行40加128分类，及实际求解/应用/重评价收费相互区分。错误含阶段、已完成计数和收费、可用初始/最近决策及真实嵌套原因或限制，未完成的实际付费前缀仍在嵌套错误中。逻辑资源账目不是耗时或 RSS。

精确比值比较只涉及已表示残差上/下界，戳累加误差不覆盖普通二极管公式全部误差。故不声称模型精确、秩、唯一性、全局非线性收敛或通用 DAE。

公开测试 R=1 Ω、I=−2 A、x=0 V、0.5 A 容差、半步阻尼；期望两方向/两接受试步后实际 x=1.5 V、缩放费用8、加法14、输入不变及正确释放。另 x=2 V 初值已满足，零方向/试步、原所有者 ID 保留。命令见英文。上述公开测试已在完整默认及独立优化门禁验证。**R2 实际 Linux 证据：**独立 V16真实场景/29实际试步，debug 与优化原始记录逐字节一致；R8组实际资源（真实容量、外部 permit、竞争费用、阶段取消及提交后不可追溯取消）通过。公开十万节点混合R/二极管/I、30万器件、40万参数，一个方向、两次试步；全步拒绝、半步残差上下界3.6824939607034732 A接受继续，诚实返回迭代限制，无部分结果；实际控制器工作318,304,368、跟踪数值峰值30,400,008字节、载荷16,000,000，debug/O3一致。真实双节点耦合非线性容差通过，再评价初值零方向。完整默认1174/0/25、四项扩展1212/0/25、49/49验收、严格默认/扩展/无默认Clippy及实际离线WASM/Node通过；独立优化33类新旧验证及四套数学评分通过；旧14/46/16原始记录及117状态/105计划逐字节一致；既有三个十万节点及100003节点非对称DC最大绝对误差3.55e−15复验通过。D3b标准及扩展远端均绿，本次远端待验。不宣称 MATLAB 对等、性能领先或正式发行。
