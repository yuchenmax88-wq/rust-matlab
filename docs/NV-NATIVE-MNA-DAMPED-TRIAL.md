# Native damped MNA correction and represented merit (D2)

[English](#scope) · [简体中文](#中文说明) · [Prior one-correction scope](NV-NATIVE-MNA-CORRECTION.md) · [Ordinary diode law](NV-NATIVE-DIODE-EVALUATION.md)

## Scope

The same authenticated native MNA evaluation and shared GMRES correction now support a caller-selected damping factor and one explicit acceptance criterion. This advances the ordinary nonlinear equation path without introducing a second solver, automatic line search, repeated Newton controller or exact-law certification.

The current API supersedes the N0c third-argument tolerance-only interface:

```rust
job.correct_native_mna_once_v1(
    &evaluation,
    gmres_policy,
    NativeMnaCorrectionPolicyV1 {
        damping: 0.5,
        acceptance: NativeMnaCorrectionAcceptanceV1::StrictRepresentedDescent(
            NativeMnaMeritScaleV1 { kcl_a: 1.0, branch_v: 1.0 },
        ),
    },
    &cancel,
)
```

The third argument is now the single `NativeMnaCorrectionPolicyV1 { damping, acceptance }`. The separate existing GMRES policy is unchanged. Damping λ is finite, with 0 < λ ≤ 1. Invalid damping, tolerances or merit scales fail during validation, before paid numerical correction. There is no compatibility overload or implicit default.

### Shared actual trial

As in N0c, the solver first produces an undamped correction δ of the represented center equation Jδ+F and must pass the original unnormalized equation's directed residual enclosure. Only then form the represented candidate x+λδ. λ=1 reuses the actual δ owner without an extra allocation or charge. For λ<1, the existing metered F64 scaling creates a real direction owner, records its capacity and paid work, and releases δ. The existing typed F64 add produces the candidate. Evaluate its real residual and Jacobian again with the same authenticated source and immutable structure. No fabricated merit from a predicted linear residual, no different device evaluator and no automatic smaller λ after rejection.

### Two mutually exclusive acceptance policies

- `RepresentedTolerance(NativeMnaCorrectionToleranceV1 { kcl_absolute_a, branch_absolute_v })`: finite nonnegative absolute A/V tolerances. All reevaluated rows must meet their applicable upper bound |F_center|+stamp-summation error. Return `WithinRepresentedTolerance`, which reports these represented residual checks, not complete physical-law accuracy.
- `StrictRepresentedDescent(NativeMnaMeritScaleV1 { kcl_a, branch_v })`: positive finite A/V scales, not tolerances. Each old and new real residual's absolute magnitude interval is enclosed with lower endpoint max(0, |center|−error), rounded down when necessary, and upper endpoint |center|+error rounded up. For each of the two unit groups take the maxima of lower and upper endpoints separately. The merit is the maximum of each group magnitude divided by its respective scale. An absent branch group contributes zero.

The actual comparison does **not** materialize a rounded quotient or floating cross-product. Exact dyadic significand products and exponent ordering compare ratios, including cases in which a quotient or cross-product would overflow or underflow binary64. It classifies:

- new upper merit strictly below old lower merit: `AcceptedForContinuation`;
- new lower merit at or above old upper merit: `MeritNotDecreased`;
- overlapping uncertainty otherwise: `MeritUncertain`.

Equality is not strict descent. A descent acceptance is **not** final represented tolerance, convergence, or a solution certificate. The same candidate can be accepted for continuation while its absolute residual remains above a separately chosen tolerance. Different physical-unit scales can genuinely change the descent decision. The caller may explicitly make another request; the current API performs only one trial.

### Receipts, failures and limits

The returned candidate and `NativeMnaCorrectionReceiptV1` retain the selected policy, actual owner identity and prior receipts. `candidate_scale` is absent at λ=1, otherwise records actual scaled owner/capacity/prepaid work; `acceptance` is a typed receipt variant. The descent receipt preserves all old/new lower/upper KCL and branch bound bits, checked row count, and actual paid work (32 per row plus 128 classification credits). A completed descent rejection includes its real bounds/receipt and completed verification payment. Arithmetic and cancellation errors include the actual failed stage and paid prefix; no candidate escapes on rejection, and the input evaluation/iterate stays immutable. Temporary direction, candidate and reevaluation owners are released according to actual lifetime; already incurred work remains charged. There is no fake outer commit, automatic fallback or hidden retry.

The comparison arithmetic is exact for the represented bound inputs; the underlying ordinary device law still has only the stamp-summation error accounting from D1a/N0b. This does not enclose every transcendental/device-formula error, prove rank or uniqueness, establish global convergence, or claim general nonlinear/DAE capability. It is a one-trial building block for a future explicit controller.

## Reproduce

```sh
cargo test --locked --offline --release --lib native_mna_correction_public_smoke -- --test-threads=1
```

The migrated public mixed R/V/I/VCCS smoke exercises the explicit tolerance policy with λ=1, then a separately requested λ=0.5 strict descent with 1 A and 1 V merit scales. From input [1,1,0.125], the known full correction target is [2,0.5,−0.75] and the half-damped target [1.5,0.75,−0.3125]. It checks the half-scale payment 12 and three-row merit payment 224, real candidate ownership, untouched original input and reclamation. No implicit retry or timing threshold.

Provisional actual Linux debug evidence (R3): 14 independent actual trials, including rejected full-step overshoot, accepted λ=0.5/0.25 descent, unit-scale-dependent decision, uncertainty and no progress; 18 ratio/15 absolute interval/16 merit controls plus invalid policy; resource R5/5 and public smoke passed, migrated genuine N0c and D1a tests passed. A real 100,000-node trial uses 300,000 mixed R/diode/current records, 400,000 packed parameters, and 100,000 structural/numeric nonzeros. The actual one-step GMRES normalized RHS norm is 1280; explicit λ=0.5 obtains a bitwise analytical candidate and reduces the represented KCL bound from 10 to 3.6824939607034732 A, accepted for continuation only. Independently replayed actual candidate meets MP150 ordinary residual references. Debug and O3 both passed with the same tracked numeric peak 29,600,008 bytes, cumulative work 473,901,015 including separately paid replay, payload 16,000,000. Full Linux quality passed: 1,170 default and 1,208 four-feature expanded tests (each 0 failed, 25 ignored), 49/49 acceptance, strict default/expanded/no-default Clippy and actual offline WASM/Node. Final detached optimized artifact passed all 26 old/new scoped filters and the three independent numerical scorers; 117 state and 105 plan raw records were byte-identical, and the supervised actual 100,003-node prior nonsymmetric DC solve max absolute error was 3.55e−15. Previous D1a remote standard CI passed; its opt-in CI is still in progress. Current D2 remote gates await this commit. No MATLAB performance claim.

## 中文说明

D2 将原生 MNA 单次修正扩展为调用方显式指定的阻尼系数和一种接受判据，沿用认证源、真实 F/J 与同一 GMRES。不是新增专用求解器、自动线搜索或完整 Newton 迭代控制器。

现有 `correct_native_mna_once_v1(&evaluation, gmres_policy, trial_policy, &cancel)` 第三参数改为唯一 `NativeMnaCorrectionPolicyV1 { damping, acceptance }`，替代旧 N0c 仅容差参数；阻尼 λ 有限且 0<λ≤1。非法阻尼、容差、尺度在数值修正前拒绝。没有旧兼容重载或隐式默认。

先通过原始未归一化表示中心方程 Jδ+F 的包络审计获得未阻尼 δ；λ=1 直接复用原 δ 所有者，不新增缩放费用；λ<1 使用共享付费 F64 缩放生成真实方向 λδ 并释放 δ。再用共享 F64 加法生成候选 x+λδ，以同一认证源、原结构实际重新评价残差与雅可比，不用线性预测残差冒充新评价。

两种接受判据互斥：

- `RepresentedTolerance`：显式有限非负 A/V 绝对容差，检查每行新评价 |F中心|+戳累加误差的向上界。返回 `WithinRepresentedTolerance`，表示满足这次表示残差容差。
- `StrictRepresentedDescent`：显式有限严格正的 KCL(A) 与支路(V)尺度，不是容差。分别对新旧残差构造绝对值下/上界，按单位组取各最大值，再按各尺度无量纲化，取两组最大值作为 merit。无支路组贡献零。比较以真实二进制数的尾数整数乘积及指数关系进行，不实际形成可能溢出/下溢或舍入的商与浮点乘积。
- 只有新 merit 上界严格小于旧下界才返回 `AcceptedForContinuation`；新下界大于等于旧上界为 `MeritNotDecreased`；其余不确定重叠为 `MeritUncertain`。相等不是下降。下降接受不等于最终容差、解或收敛；不同物理单位尺度可能改变决定。拒绝后由调用方显式决定是否另一请求，当前没有自动缩小 λ 或重试。

收据记录真实策略、实际候选所有者、原有分阶段工作、可选缩放收据与强类型 acceptance。下降判据收据包括新旧两单位组上下界原始位、行数及实际付费（每行32+分类128）；完成的下降拒绝保留真实判据与已付费验证，算术/取消有真实失败阶段与前缀。失败不返回候选、已发生工作仍扣费、原始评价和迭代不修改，临时方向和评价按生命周期释放。

精确二进制比较仅针对已表示边界；D1a 普通模型的戳累加误差不覆盖二极管全部函数误差。故不声称精确物理定律、秩/唯一性、全局非线性收敛或通用 DAE。

公开小算例先 λ=1 绝对容差，再独立请求 λ=0.5 严格下降，核对候选 [1.5,0.75,−0.3125]、真实缩放费用12、三行 merit 费用224、原输入不变及资源释放。命令见英文段落。当前 R3 Linux debug 实际暂定证据：14次独立真实试步（全步过冲拒绝、半/四分之一步下降、单位尺度判定改变、不确定、无进展），18比值/15绝对包络/16 merit 控制及非法策略、R5/5、公开测试和迁移 N0c/D1a 真实测试通过。真实十万节点、30 万 R/二极管/电流源、40 万参数及十万结构/数值非零；实际单步 GMRES 归一 RHS 范数1280、显式 λ=0.5 候选逐位等于解析值，表示 KCL 上界从10 A降至3.6824939607034732 A，仅接受继续。独立实际重评价通过 MP150 普通残差参考。debug 和 O3 均通过，受追踪数值驻留峰值29,600,008字节、累计工作473,901,015（含独立实际重评价）、载荷16,000,000。完整 Linux 默认1170/扩展1208各零失败、25忽略，49/49验收、严格默认/扩展/无默认Clippy及实际离线WASM/Node全过；最终独立 O3 26类新旧验证和三套独立数学评分通过；117状态/105计划原始记录逐字节一致、监督实跑旧100003节点非对称 DC 最大绝对误差3.55e−15。上一 D1a 标准 CI 通过、扩展进行中，本次 D2 远端待验。不宣称 MATLAB 性能对比。
