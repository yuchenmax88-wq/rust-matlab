# Native MNA retained-direction application (D3b)

[English](#scope) · [简体中文](#中文说明) · [D3a ownership](NV-NATIVE-MNA-OWNERSHIP.md) · [D2 damped trial](NV-NATIVE-MNA-DAMPED-TRIAL.md)

**Current extension D3c:** the public bounded nonlinear controller now uses this retained-direction foundation. The evidence below describes the D3b stage. [D3c API and scope](NV-NATIVE-MNA-CONTROLLER.md).

**当前 D3c 扩展：**公开有界非线性控制器已复用这套保留方向底座，下文为 D3b 阶段证据。[D3c 接口与范围](NV-NATIVE-MNA-CONTROLLER.md#中文说明)。

## Scope

D3b factors the actual candidate application from the existing single-trial correction into one private `apply_direction` operation. It uses the already solved, original-equation-audited undamped delta from the one shared GMRES path. It adds no numerical solver, public interface, accepted-state controller, automatic line search, convergence policy or performance claim.

A private `DirectionLease` has two cases:

- Owned: the existing D2 public `correct_native_mna_once_v1` consumes its actual undamped vector. With damping λ=1, add directly from that vector then release it; with λ<1, perform one genuine shared metered F64 scale, release the original vector at its existing early-drop boundary, then add from the scaled owner and release it.
- Borrowed: a short reference to a genuine retained audited delta, with no extra pin, Arc acquisition or copied numeric buffer. Each application independently forms x+λδ from the same original iterate. λ=1 requires no scale operation; λ<1 creates its own transient scaled owner. The caller's original vector stays live across attempts and is released only by its actual owning scope. Results are independent candidates, not successive steps from already updated x.

Both paths use the same scale/add primitives, actual resource meter, failure prefix and cancellation checks. The new inner operation returns the candidate plus optional scale and addition receipts. It does not itself reevaluate F/J, accept the candidate or claim merit descent. The existing D2 public facade still reevaluates and checks its single explicit acceptance policy as before; an internal borrowed-direction application alone is not a solved or accepted state.

## Authentic origin binding

Numeric owner IDs are context-local, so matching an integer ID is insufficient. The private solved prefix now retains a borrow of the actual origin job, the original iterate and residual owner IDs and the actual GMRES receipt. Before any candidate scaling/addition work or admission, the application verifies the genuine origin job reference; actual context Arc identities, job keys and owner contexts of the direction/evaluation/source/structural and numeric coordinate pins; and consistency of the recorded iterate, residual, structure and solver owner IDs.

This is a fixed set of genuine identity checks, independent of the number of nodes, matrix entries or devices (O(1)), not a scan of the numerical arrays or a second full solve validation. Mismatched provenance, including genuinely coincident context-local owner numbers, refuses as WrongSource with the completed solve prefix and no new application charge. Invalid damping also refuses before application work. The original input and retained direction are immutable; cancellation or failed application cannot return a partial candidate. Existing work is still charged.

The public API, numeric results, D2 receipts, diagnostic behavior and owned-vector early-release schedule remain unchanged. Internal simultaneous metadata role accounting explicitly includes the retained direction and transient scaled direction where they coexist. This is a necessary ownership/resource foundation for a future controller that can make multiple controlled trials of one audited direction, not a completed public controller.

## Reproduce

```sh
cargo test --locked --offline --release --lib native_mna_correction_public_smoke -- --test-threads=1
```

The public source test retains a genuine solved correction of the mixed R/V/I/VCCS example from x=[1,1,0.125]. It applies that one borrowed direction twice: λ=1 gives the reference [2,0.5,−0.75], λ=0.5 gives [1.5,0.75,−0.3125] (within the test's 1e−12 tolerance). Both addition receipts charge 21; the full application has no scale receipt and half damping charges 12 for actual scaling. The same direction owner and original iterate survive both attempts. Dropping each candidate restores the retained-direction baseline; dropping the actual retained direction restores the previous baseline. This is actual candidate application, not nonlinear convergence or an elapsed-time benchmark.

Actual Linux debug and optimized R2 evidence: independent V four real solved groups, 18 actual retained-direction applications and 28 invalid damping cases; R six groups including five genuine cross-context collision controls. D3a/D2/D1a/N0c independent mathematical scores and prior D2/D1a/N0c raw JSON 14/46/16 unchanged, previous actual filters passed. A separate genuine 100,000-node mixed R/diode/current case has 300,000 device records, 400,000 packed parameters and 100,000 structural/numeric nonzeros. One actual GMRES step obtains the retained direction; two actual borrowed applications at λ=1 and 0.5 spend 7n and 11n application work, with separately paid actual reevaluations and merit decisions. Full candidate rejected at 142.4131591025766 A; half candidate strictly accepted for continuation at 3.6824939607034732 A. No second solve, actual original δ owner remains identical; both candidate F/J match independent MP150 ordinary references. Observed tracked numeric resident peak 30,400,008 bytes, cumulative work 477,801,143 credits including separately paid reevaluations/merit, ingress 16,000,000 bytes, actual cleanup. Full default quality passed (1,171 passed, 0 failed, 25 ignored), four-feature union (1,209/0/25), 49/49 acceptance, strict default/union/no-default Clippy, and actual offline WASM/Node. Independent optimized 31 scoped current/prior groups and all three numerical scores passed; prior 14/46/16 raw JSON records and 117 transient state/105 plan records were byte-identical. All three prior 100,000-node optimized scale tests passed, plus the 100,003-node nonsymmetric DC maximum absolute error 3.55e−15. D3a standard CI completed successfully; opt-in and this commit remote gates pending. No MATLAB or speed comparison.

## 中文说明

D3b 将同一原生 GMRES 已求得且原始表示方程审计通过的未阻尼 δ 接入唯一内部候选应用函数 `apply_direction`。不新增数值求解器、公开接口、自动线搜索、收敛策略或性能声明。

内部 `DirectionLease` 有真实所有权或短借用两种模式：

- Owned（既有 D2 公共单次修正）：λ=1 直接从真实 δ 加法形成候选后释放；λ<1 使用既有付费缩放生成真实方向，在原早释放边界归还 δ，再从缩放所有者加法并释放。
- Borrowed：短借用调用方保留的同一个已审计 δ，不克隆 pin/Arc，不复制数值。每次独立以原迭代 x 和同一 δ 计算 x+λδ，λ=1 不分配缩放缓冲，λ<1 新建实际临时缩放所有者。原 δ 由其真实拥有者在所有试步之后释放，不将前一候选冒充下一步的原迭代。

两者共用同一个缩放/加法、实际资源计费、错误前缀及取消检查。应用函数只返回候选及实际可选缩放/加法收据，**不执行接受判据**。D2 公开接口仍真实重评价 F/J 并按原显式策略检查一次；借用候选应用不等于接受、求解或收敛。

实际身份绑定：数值 owner ID 只在各上下文内有效，整数相同不足以证明同一来源。私有已求解前缀保留真实 origin job 借用、原迭代/残差所有者 ID 及真实 GMRES 收据。应用前检查真实 origin job 指针、方向/评价/源/坐标 pin 的上下文 Arc 身份、job key 和所有者上下文，以及迭代、残差、结构和 GMRES 所有者 ID 一致性。固定数量的真实身份检查不扫描数组，工作量不随节点和矩阵规模增长。真实跨上下文整数 ID 冲突也必须拒绝；WrongSource 或非法阻尼发生在新的应用计费/分配前，实际已付求解前缀保留。失败不返回部分候选，原 x 和保留 δ 不变，已发生费用仍扣除。

公开 D2 接口、数值、收据、诊断和 Owned 原早释放行为不变；内部同时元数据预算涵盖真实保留方向与缩放方向并存的阶段。这是后续多试步控制器的底座，D3b **尚未实现公开多试步控制器**。

公开测试实际保留混合电路的一次求解方向，从原 x=[1,1,0.125] 分别调用 λ=1 与 λ=0.5，核对参考 [2,0.5,−0.75] 和 [1.5,0.75,−0.3125]（1e−12 容差），加法费用均21，半步缩放12而全步无缩放收据；同一真实 δ 所有者和原输入均保留。逐个释放候选后恢复保留方向基线，最后释放真实 δ 恢复原基线。命令见英文段落。

R2 Linux debug 与优化实际证据：独立 V4 组真实求解、18次实际保留方向应用、28非法阻尼，R6组含5真实跨上下文 ID 冲突控制；D3a/D2/D1a/N0c 数学评分及 D2/D1a/N0c 14/46/16 原始 JSON 不变，既有实际过滤测试通过。另一个真实十万节点、30万电阻/二极管/电流源、40万参数算例，结构/数值非零十万；一个实际 GMRES 迭代得到同一真实保留 δ，两次 Borrowed λ=1/.5 应用分别付费7n/11n，另行真实重评价及 merit 决定。全步142.4131591025766 A拒绝、半步3.6824939607034732 A接受继续；无第二次求解，真实 δ 所有者不变，两候选 F/J 独立 MP150 普通参考通过。debug与优化跟踪数值峰值30,400,008字节，累计工作477,801,143（含另行重评价/merit），载荷16,000,000，真实清理。完整默认质量1171/0/25、四项扩展1209/0/25、49/49验收、严格默认/扩展/无默认Clippy及实际离线WASM/Node通过；独立优化31类新旧验证及三套数学评分通过，旧14/46/16原始JSON和117状态/105计划逐字节一致，三个既有十万节点优化算例通过，100003节点非对称DC最大绝对误差3.55e−15。上一D3a标准CI通过，扩展与本次远端待验。不宣称 MATLAB 对比、性能领先或正式发行。
