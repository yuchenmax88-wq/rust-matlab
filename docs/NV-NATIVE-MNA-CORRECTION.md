# Native static MNA one-correction operation (N0c)

**Current API (D2):** historical N0c tolerance-only argument below is superseded by `NativeMnaCorrectionPolicyV1 { damping, acceptance }`; the old signature is not available. The current public smoke has migrated. For a full undamped represented-tolerance trial, pass `damping: 1.0` and `acceptance: RepresentedTolerance(tolerance)`; see [D2](NV-NATIVE-MNA-DAMPED-TRIAL.md). Historical evidence below remains N0c scope.

**当前 D2 接口：**下文 N0c 仅容差第三参数已替换为显式 `NativeMnaCorrectionPolicyV1 { damping, acceptance }`，旧签名不再可用，公开测试已迁移。原无阻尼表示容差试步请选择 `damping: 1.0` 和 `acceptance: RepresentedTolerance(tolerance)`，详见[D2](NV-NATIVE-MNA-DAMPED-TRIAL.md#中文说明)。历史证据仍为 N0c 范围。

**Current extension D1a:** the same static source and F/J evaluation now include tag 6 Shockley diodes with two packed SI parameters. This N0c document describes the historical static linear correction gate, not verified nonlinear convergence. [Current API and limits](NV-NATIVE-DIODE-EVALUATION.md).

**当前 D1a 扩展：**同一静态源及 F/J 评价新增 tag 6 Shockley 二极管、两项紧密 SI 参数；本 N0c 文档是原静态线性修正验收，不代表非线性收敛证明。[当前接口与范围](NV-NATIVE-DIODE-EVALUATION.md#中文说明)。

## Scope and API

The new Rust host operation `JobBudgetV1::correct_native_mna_once_v1(&evaluation, policy, tolerance, &cancel)` consumes an authenticated N0b `NativeMnaEvaluationV1` from the same job. It returns `(PinnedF64V1, NativeMnaCorrectionReceiptV1)` only after the correction and final residual checks succeed. The existing evaluation and iterate remain immutable. This is one correction of a supported static linear R/V/I/VCCS equation, not a general nonlinear iteration driver.

`policy` is the existing explicit `GmresPolicyV1`. `tolerance` is `NativeMnaCorrectionToleranceV1 { kcl_absolute_a, branch_absolute_v }`; the two tolerances must be finite and nonnegative, with physical units separate. Node equations are checked in amperes, independent voltage-branch equations in volts. No default tolerance or fallback solver is selected.

### What actually happens

1. Authenticate the input evaluation, its retained source/structure and all actual owner identities, validate the explicit tolerances and solver policy, then pay for original canonical numeric CSC validation.
2. Form the actual negative residual, normalize the represented rows of J and -F, validate the normalized CSC, and use the **existing shared GMRES** for a private correction trial. No alternate device-specific solver is introduced. A zero row with incompatible nonzero RHS is refused.
3. Before the private correction can be accepted, audit the original **represented center equation** Jδ+F, not merely the normalized solver residual. The directed interval arithmetic encloses the represented product-and-sum result; a conservative lower row scale forms its threshold 64 × binary64 EPSILON × scale. Exact products avoid unnecessary widening. Any row that cannot establish the required bound is refused. This is not a full physical-model or device-formula rounding certificate.
4. Compute the actual candidate x+δ through the shared typed F64 operation, then rerun the same N0b authored residual/Jacobian evaluator against the unchanged source and structure. Check every row's upward bound |F_center|+F_sum_error against its applicable explicit A or V tolerance. No division by a rounded-to-zero scale or acceptance based solely on the normalized solve.
5. Return only the candidate and its receipt after the final verification seal. Temporary negative RHS, row scaling, normalized values/RHS, audit and correction/evaluation owners are released according to their real lifetimes. On failure, there is no returned partial candidate; already incurred work remains charged and the typed error includes the actual completed stages and available failure prefix. The original evaluation is unchanged.

The receipt includes original/normalized CSC paid work, the actual negative RHS/normalization/solver/original audit/candidate addition/reevaluation/verification receipts, real final candidate owner ID, separate input and output identities, actual allocation capacities as applicable and the maximum verified node/branch residual bound bits. The error carries the explicit stage, completed per-stage paid totals and typed cause. These are resource and represented-numerical checks, not a guarantee of rank, invertibility, uniqueness, global convergence, total physical model accuracy, or universal DAE support.

## Public reproducible example

```sh
cargo test --locked --offline --release --lib native_mna_correction_public_smoke -- --test-threads=1
```

The current public smoke constructs two node voltages and one independent voltage-branch unknown; mixed R/V/I/VCCS devices include a nonsymmetric Jacobian. The input iterate is [1,1,0.125], the mathematical target [2,0.5,-0.75]. The public test first requests explicit zero-breakdown GMRES (restart 3, at most 9 iterations), which must refuse a nonorthogonal rounded fourth basis vector in dimension three. A separate caller request uses restart 3, at most 100 iterations, relative tolerance 2e−14, orthogonality tolerance 1e−10 and breakdown/pivot thresholds 1e−14; both KCL/branch tolerances are 2^-38 in their respective units. This is not an automatic retry or fallback. It checks all three candidate values within 1e-12, original audit three rows, both final bound maxima within tolerance, original iterate unchanged, candidate owner identity and actual release after dropping the candidate. This describes the test, not a claim that it has passed on every platform.

Actual Linux debug and optimized O3 host tests: 16 independent circuit cases (actual delta, original F/J and row enclosures), 22 outward-audit controls, 15 final bound controls, seven threshold controls, six resource groups including genuine competing-job admission and cancellation/ownership. Public smoke passed both explicit policy cases. The standalone public 100,000-node diagonal correction test consumes 200,000 real R and I device records, has 100,000 nonzero right-hand sides and 100,000 structural/numeric nonzeros. All candidate components are bitwise equal to the analytical target, one GMRES iteration, actual RHS norm 512, final KCL bound zero with zero tolerance. Observed tracked numeric resident peak 24,000,008 bytes, cumulative work 170,054,318 credits, ingress 10,400,000 bytes; this is not process RSS or measured speed. Actual debug and optimized O3 scale tests passed with identical tracked resource totals. Full Linux quality passed: 1,167 tests (0 failures, 25 ignored), 49/49 acceptance checks, strict default Clippy and actual offline WASM/Node. The expanded feature union (`runtime-lu-condition-experimental`, `runtime-linux-resource-observation-experimental`, `mat5-mxdouble-experimental`, `native-gemm-pulp-experimental`) passed 1,205 tests (0 failures, 25 ignored), strict expanded and no-default Clippy. An additional unchanged legacy feature `mat5-typed-experimental` has two strict chunks-exact style lints; this is not an all-features-clean claim. Final independent optimized artifact passed all 22 old/new scoped filters; older numerical integration oracles retained 117 state and 105 plan records byte-identically, and supervised actual 100,003-node prior nonsymmetric DC solve max absolute error 3.55e−15. N0b remote standard and opt-in runs passed, N0c platform runs pending. No timing/throughput or MATLAB comparison, release or coverage extrapolation.

## 中文说明

N0c 新增 Rust 宿主接口 `JobBudgetV1::correct_native_mna_once_v1(&evaluation, policy, tolerance, &cancel)`，使用同一任务内 N0b 认证的原生静态 R/V/I/VCCS 方程评价，返回通过校验的候选向量及实际收据。不是为不同电路新增求解器，而是把原有结构、元件残差、雅可比、共享 GMRES 与复核流程连接起来。输入源、结构、评价和迭代向量均不修改。这里只完成一次静态线性方程修正，不是通用非线性迭代器。

调用方显式提供现有 `GmresPolicyV1` 和 `NativeMnaCorrectionToleranceV1 { kcl_absolute_a, branch_absolute_v }`。两个容差有限且非负，节点 KCL 按安培、独立电压源支路方程按伏特分别检查，不混用单位，不静默选择容差或降级算法。

- 认证所有真实输入所有者，付费校验原始数值 CSC，构造 -F，按行归一化 J 和 RHS，校验归一化 CSC，调用既有 GMRES 得到私有候选修正 δ；不一致零行拒绝。
- 接受 δ 前必须用原始**已表示中心方程** Jδ+F 审计，而不仅依赖归一化残差。定向区间包络真实表示值的乘积与求和，保守行尺度形成 64×binary64 EPSILON×尺度阈值，不能证明满足该阈值即拒绝。它不包含器件公式全部舍入误差，也不是完整原始物理定律的认证。
- 共享类型化 F64 加法形成真实 x+δ，再调用同一 N0b 元件评价与原结构。逐项比较向上界 |F中心|+戳累加误差 与相应 A/V 容差，最终验证封存通过后才返回候选。
- 按实际生命周期归还负 RHS、行尺度、归一化数组、审计与修正/重评价的临时所有者；失败不返回部分候选，已发生工作仍扣费。真实收据记录输入/候选所有者、分阶段实际容量、工作量、原方程审计以及最终两类残差上界。错误包含真实失败阶段及已完成付费和可用失败前缀，不虚构求解成功。

公开测试采用两个节点电压和一个电压支路未知量的混合 R/V/I/VCCS 电路，具有非对称雅可比；迭代 [1,1,0.125]，数学目标 [2,0.5,-0.75]。首先显式请求零 breakdown 阈值（restart=3、最多9次），三维问题的舍入非正交第四基向量须拒绝；另一次独立的调用方请求采用 restart=3、最多100次、相对容差 2e−14、正交阈值 1e−10、breakdown/pivot 阈值 1e−14。两类单位容差均为 2^-38，不存在自动重试或降级；检查候选与目标差小于 1e-12、原方程3行审计、两类最终上界、原输入未变与候选真实所有权及释放。命令见英文段落。此处描述测试内容，实际结果等待最终日志。

Linux debug 和 O3 实际独立数学 16 场景、22 包络控制、15 最终上界控制、7 阈值控制、6 资源组及公开测试通过。独立十万节点、20 万真实 R/I 元件、十万个非零 RHS、结构及数值非零均十万；一次 GMRES、实际 RHS 范数512、候选逐位等于解析解、最终 KCL 上界及容差均为零。debug 和 O3 实测受追踪数值驻留峰值 24,000,008 字节、累计工作量 170,054,318、输入载荷 10,400,000 字节。非进程 RSS 或速度结论。完整 Linux 质量 1167/0/25、49/49 验收、严格默认 Clippy 与真实离线 WASM/Node 通过；四项扩展功能组合 1205/0/25、严格扩展及无默认 Clippy 通过。另一个未改动的旧实验功能 mat5-typed-experimental 有两项 chunks-exact 风格 lint，不宣称全功能组合严格通过。最终独立 O3 产物 22 类新旧验证全部通过；既有数值基准 117 状态/105 计划逐字节一致，监督实跑原十万零三节点非对称 DC 求解最大绝对误差 3.55e−15。N0b 远端标准与扩展均通过，N0c 远端平台待核验。不在此推出秩、可逆性、唯一性、全局收敛、完整物理模型准确性、通用 DAE、MATLAB 对等/速度或正式发布结论。
