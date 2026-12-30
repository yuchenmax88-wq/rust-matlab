# Native MNA mode-qualified correction and controller (N1b)

[English](#scope) · [简体中文](#中文说明) · [Mode evaluation (N1a)](NV-NATIVE-MNA-MODE-EVALUATION.md)

## Scope

N1b extends the existing typed native Rust host correction and nonlinear controller in place to authenticated Static, Initial, Backward Euler (BE) and BDF2 evaluations. It reuses the **same solver and controller**: native CSC validation, normalization, audited GMRES correction, damped candidate application and the bounded retained-direction continuation loop. It does not add a separate transient solver. The controller solves one caller-defined immutable equation system. Successful correction/solve is represented residual acceptance, not accepted physical state, initial-condition consistency of a general DAE, time integration, automatic history update, adaptive time stepping, energy audit, rank/uniqueness or universal convergence.

### Actual equation authority and history

The existing JobBudgetV1::correct_native_mna_once_v1 and solve_native_mna_v1 entrypoints consume an actual N1a evaluation; the nonlinear route additionally requires its existing genuine permit. There is no second raw caller-supplied mode, timestep, or history override. Source, structure and branch-kind owner, current iterate, history pins, F/error/J and CSC coordinates must authenticate within the actual job/context. The sealed method, history owner identities, raw step words and actual coefficient receipt must match the actual view. Context-local IDs alone are not authority.

For each candidate, the evaluator recomputes the same mode's coefficients and F/J using the original immutable history refs. The initial input can legally alias previous or older; on promotion, the new current iterate does not replace that original historical pin. Previous/older are genuine supplied arrays, not certified predecessor states. Retries reuse precisely the audited direction for that equation system, not another solver call, and differing genuine equation identities are rejected before attempting a merit/decision calculation. The returned iterate owns its actual result; failed terminal operations do not expose an accepted intermediate state.

### Policy and row-unit semantics

The policy fields are now physical row-group units, rather than KCL vs branch index:

- NativeMnaCorrectionToleranceV1 { absolute_a, absolute_v }: finite, nonnegative A/V represented-residual tolerance.
- NativeMnaMeritScaleV1 { scale_a, scale_v }: finite, strictly positive A/V scales for the exact strict-merit comparison.
- Receipt maxima are max_ampere_upper_bits and max_volt_upper_bits; absent group maximum is zero. MeritBounds arrays remain [A,V]. The legacy KCL/branch field names and aliases are intentionally not retained.

| Row | Static | Initial | BE/BDF2 |
| --- | --- | --- | --- |
| Node KCL | A | A | A |
| Independent V branch | V | V | V |
| Capacitor branch | not admitted | V | A |
| Inductor branch | not admitted | A | V |

The same borrowed row-unit helper drives the public row-unit query and actual paid correction scans. Final tolerance and scaled merit operate on the corresponding A/V group, including storage branch equations. Initial already-within-tolerance returns without a direction. Strict merit improvement is permission to continue, not final tolerance success.

The original-direction audit is distinct from these physical-unit acceptance tests. It encloses F+Jδ for the represented center equations and compares each row to its own lower scale using directed arithmetic. It neither includes the represented stamp-summation interval Fsum nor uses the user physical tolerance for this audit. There is no cross-unit sum in this check. GMRES can satisfy its global residual criterion while a near-zero original row still fails this strict relative enclosure. That is a typed audit refusal (with actual unit and enclosure words), not accepted correction. The later tolerance/merit decision uses the actual primary rounded stamp-summation bound, which is not certification of the complete physical device law, numerical truncation error, energy balance or solution error.

### Disjoint resource evidence

No new numeric history buffers or solver roles are needed. The existing 24n-byte original audit scratch remains. For n actual rows and k numerical nonzeros, uniform logical unit-lookup pricing adds four credits per checked row: original audit 40n+256k, verification and controller initial check 20n, direct merit 36n+128, controller decision 44n+128. These are logical measured/accounted work, not CPU time. Existing cancellation boundaries are preserved: audit and verify can finish an already-authorized row, while merit/controller post-pay polls refuse before reading that row when canceled.

The caller's initial evaluation is not charged again. Every actual BE/BDF2 candidate reevaluation charges coefficients separately (BE 8, raw-equal BDF2 16, unequal BDF2 24), along with the actual ordinary evaluator work. A successful single correction carries the full actual evaluation receipt; completed correction/error records and aggregate nonlinear work distinguish reevaluation_coefficient from reevaluation. Static and Initial have no coefficient receipt. A failed reevaluation keeps only prior completed aggregates; its nested NativeMnaModeEvaluationErrorV1 carries the actual inner failed prefix and optional previously sealed coefficient receipt. Before coefficient seal there is only the inner prefix; after seal, the coefficient receipt is counted separately exactly once. Failure after a successful evaluation during verification/decision preserves both completed charges. The candidate's genuine resources are released on refusal; prior spent work is not refunded.

### Verified Linux R2 boundary

Independent actual V5/R5 passed in Linux debug and optimized builds; 103 trace lines are byte-identical. Genuine BDF2 history aliases and A/V tolerance controls passed. The independently frozen mixed storage/diode success controls: a 5%-of-initial-current tolerance case succeeds in three trials/two directions; exact equilibrium in the L block succeeds at strict tolerance in six trials/five directions. The original strict trajectory remains an honest refusal: after two accepted continuations and one rejected trial, its third direction is refused on near-zero Ampere row 1, center linear residual 3.847381643876999e−18 above its original row threshold 6.2562126601930234e−30 despite global GMRES convergence. No threshold is weakened. R5 verifies real authority, permanent new-history ingress, paid row cancellation including the post-callback envelope, disjoint coefficient/error prefixes and cleanup.

Public actual scale uses 131,072 grounded electrical nodes plus 131,072 capacitor branches, 262,144 unknowns and 393,216 R/C/I devices. Two analytic dyadic classes give one actual audited BE GMRES direction/trial, represented residual zero, K=524,288 numerical entries, same genuine immutable history; a separate Initial evaluation of that iterate on the same structure has zero directions and correct A/V row units. Controller paid work 339,480,072 (including 8 independent coefficient credits); tracked numeric resident peak 77,594,632 bytes, ingress 24,117,248 bytes. Debug and optimized agree. This is not wall-clock/RSS evidence or accepted physical time.

Full default quality 1,177/0/25, four-feature union 1,215/0/25, 49/49 acceptance, strict default/union/no-default Clippy and actual offline WASM/Node passed. Twelve independent optimized scoped groups and six mathematical scores passed; N1a18, D1a46/D2 14/N0c16/D3c16+29 actual raw records and prior 117 state/105 plan byte-identical; prior large 100,003-node nonsymmetric DC maximum absolute error 3.55e−15. This commit remote CI pending. No speed, MATLAB equivalence or transient physical validation is asserted.

## 中文说明

N1b 将已有原生 Rust 公开修正函数和有界非线性迭代控制器原位扩展到真实认证的 Static、Initial、后向欧拉（BE）及 BDF2 方程评价，**仍只有同一套求解器和控制器**：真实 CSC 检查、归一化、原方程审计 GMRES 方向、阻尼候选应用及复用方向的有限回退循环，不新增另一套瞬态求解器。一次操作只处理调用方定义的一套不可变方程；成功代表表示残差接受，不代表接受物理时间状态、通用 DAE 初值一致性、时间积分、自动历史推进、时间自适应、能量审计、秩/唯一性或普适收敛。

### 真实模式与历史权限

已有 JobBudgetV1::correct_native_mna_once_v1、solve_native_mna_v1 接受真实 N1a 评价，后者仍需原真实 permit。修正入口没有第二份用户可覆盖的模式、步长或历史参数。原认证源、结构和分支种类所有者、当前迭代、历史、F/error/J 及 CSC 坐标均需同实际任务/上下文身份，封存的模式、历史所有者 ID、步长位及系数收据需与真实借用视图一致。上下文局部数字 ID 单独不能证明身份。

每次候选真实重评价都用原不可变历史引用和同一模式计算系数及 F/J。原输入合法地别名 previous/older 时，即便接受继续并将候选作为新迭代，也不替换那个原历史引用。历史是调用方提供的真实数据，不是已认证的前一接受物理状态。每次缩阻尼复用同一方程系统的已审计方向，不重复求解；不同方程身份在 merit/决策计费之前拒绝。成功返回真实候选所有者，失败不提供部分已接受迭代。

### 实际行量纲与策略

新字段表示物理残差行分组，而非 KCL 行/支路索引：

- NativeMnaCorrectionToleranceV1 { absolute_a, absolute_v }：有限非负 A/V 表示残差绝对容差。
- NativeMnaMeritScaleV1 { scale_a, scale_v }：有限严格正的 A/V 比较尺度。
- 收据最大值字段为 max_ampere_upper_bits、max_volt_upper_bits；空分组最大值为零，MeritBounds 两项保持 [A,V]。旧 KCL/支路字段及别名不保留。

| 残差行 | Static | Initial | BE/BDF2 |
| --- | --- | --- | --- |
| 节点 KCL | A | A | A |
| 独立电压源支路 | V | V | V |
| 电容支路 | 不准入 | V | A |
| 电感支路 | 不准入 | A | V |

公开行单位读取及实际计费修正扫描共用真实借用 helper。判断最终容差与缩放 merit 时按实际 A/V 分组，包括储能支路。初值已满足时不发出方向。严格 merit 下降仅表示可接受继续，不表示最终容差成功。

原方向审计与上述容差判断是两件事：采用有向舍入包络计算表示中心方程 F+Jδ，逐行与本行自身下界尺度比较，不在审计中加 Fsum、引入用户 A/V 容差或跨单位求和。GMRES 全局残差收敛后，严格原方程相对审计仍可能在近零行拒绝；这是带实际单位和包络位的类型化拒绝，而非接受修正。随后容差/merit 使用真实主舍入戳的累加误差上界，并不认证完整物理器件公式、离散截断误差、能量平衡或解的误差。

### 分离真实资源计费与错误证据

不拷贝历史缓冲，不新增求解器数值角色，原审计暂存仍为 24n 字节。实际 n 行、k 数值非零时，统一行单位查询每付费行新增4工作额度：原审计 40n+256k、修正验证及控制器初值检查 20n、直接 merit 36n+128、控制器决策 44n+128。这里是逻辑账目，不等于 CPU 时间。保留既有取消边界：审计/验证可完成已经授权的当前行，merit/控制器在付费后已有的取消检查拒绝本行读取。

不重复收费原调用方初始评价。每次 BE/BDF2 候选真实重评价独立计算系数收费（BE 8，原始步长相同 BDF2 16，不同 BDF2 24），与实际主评价收费分离。成功单次修正持有完整实际评价收据；修正已完成费用和非线性累计费用分别记录 reevaluation_coefficient 与 reevaluation；Static/Initial 无系数收据。重评价失败只保留先前已完成累计，NativeMnaModeEvaluationErrorV1 内嵌实际失败阶段费用前缀及可选已封存系数收据，系数封存前仅有内部前缀，封存后独立计入一次；成功重评价后若验证/决策失败，两项已完成费用仍保留。失败释放真实候选资源，已消费工作不退还。

### R2 实际 Linux 验收

实际独立 V5/R5 debug/O3 通过，103 条轨迹记录逐字节一致。真实 BDF2 历史别名和 A/V 容差控制通过；独立冻结的混合储能/二极管两项对照：5%初始电流容差三试步/两方向成功，L 支路初值精确平衡时严格容差六试步/五方向成功。原严格轨迹诚实保留拒绝：两次接受继续与一次试步拒绝后，第三方向全局 GMRES 收敛但近零 Ampere 第1行中心线性残差3.847381643876999e−18大于原阈值6.2562126601930234e−30，真实拒绝；不放宽审计。R5 真实权限、显式历史永久载荷、付费行及回调后的取消包络、独立系数/错误前缀和释放通过。

公开131,072节点+131,072电容支路、262,144未知量、393,216个R/C/I器件，两个独立精确 dyadic 类，一次实际审计 GMRES BE 方向及试步，表示残差为零，数值524,288项，真实不可变历史保留；同一结构再次 Initial 评价零方向、A/V 行单位切换正确。实际控制器工作339,480,072（含独立系数8），跟踪数值峰值77,594,632字节，载荷24,117,248字节；debug/O3一致。非耗时/RSS或物理接受时间证据。

完整默认1177/0/25、四项扩展1215/0/25、49/49验收、严格默认/扩展/无默认Clippy、实际离线WASM/Node通过；独立优化12类、六套数学评分，N1a18、D1a46/D2 14/N0c16/D3c16+29原始记录及117状态/105计划逐字节一致，既有100003节点非对称DC最大误差3.55e−15；本次远端待验。不作性能、MATLAB 对等或瞬态物理验收声明。
