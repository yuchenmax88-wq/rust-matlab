# Native ordinary Shockley diode evaluation (D1a)

[English](#scope) · [简体中文](#中文说明) · [Static MNA structure](NV-NATIVE-MNA-STRUCTURE.md) · [Residual/Jacobian](NV-NATIVE-MNA-EVALUATION.md)

## Scope

The same authenticated native MNA source, immutable structural CSC and authored residual/Jacobian operation now admit a two-terminal static Shockley diode with the existing R/V/I/VCCS devices. This is an ordinary binary64 constitutive-law evaluation and analytic derivative, not a circuit-specific solver, verified exact transcendental evaluation, or general nonlinear convergence guarantee.

Use the existing five-U64 topology record (kind, from, to, sense+, sense−). Diode tag is **6**; both unused sense fields are U64::MAX. The two distinct terminals are valid non-ground nodes or the terminal ground identifier. Parameters are packed in record order: R/V/I/VCCS consume one finite F64 each, a diode consumes exactly two F64 values [Is in amperes, nVt in volts], both strictly positive and finite. The parameter owner is a single actual immutable pin; no per-device shadow arrays or hidden record conversion. No fixed historical bias, saturation-current, thermal-voltage or device-count engineering limit is imposed on this ordinary path. It is subject to representability, resource admission and the actual implemented arithmetic's acceptance checks.

For voltage difference v = V(from)−V(to), the model is

- current I = Is · expm1(v/nVt), directed from the first terminal to the second;
- differential conductance g = (Is/nVt) · exp(v/nVt), strictly positive on an admitted evaluation;
- residual contributions +I and −I on the non-ground terminal rows and signed g contributions on the non-ground terminal × terminal Jacobian contacts.

At zero v the diode current is zero but its conductance is nonzero if representable; the structural contacts do not disappear. The shared structural CSC is independent of numerical zero and cancellation. Numeric zero compaction/uncertain cancellation checks remain those of N0b. Both source bind and evaluation advance the actual variable parameter offset; the old specialized *linear-only* DC compile path does not accept diode tag 6.

## Ordinary profile and arithmetic

The evaluation uses a compensated terminal difference and bias quotient, expm1 for near-zero behavior, and a significand/exponent representation to carry exponential and Is/nVt factors without prematurely overflowing or underflowing an isolated intermediate factor. A large exponential need not be directly representable as a binary64 value if the final current and derivative are representable by this algorithm. There is no blanket promise that every mathematically representable final combination is admitted. Actual invalid/nonfinite inputs and failed arithmetic or nonzero erasure refuse with typed diagnostics. Relevant codes distinguish voltage-difference overflow, bias quotient arithmetic/erasure, exponential-scale arithmetic, current arithmetic/erasure and derivative arithmetic; source errors distinguish invalid Is/nVt with record and parameter ordinal. No exponent clipping, artificial derivative floor, or silent fallback.

This is the ordinary performance-oriented law: platform binary64 exp/expm1 and compensated/scaled arithmetic, not bitwise or externally certified exact transcendental output. Future optimized implementations and a verified/high-assurance law profile must be separately specified, measured and validated; no silent profile substitution. The current API does not expose that future verified profile. The residual `residual_sum_error()` bounds summing the already-rounded stamps, not the total diode law evaluation error. Likewise the represented Jacobian assembly checks do not prove an exact analytic law value. Tests with independent high-precision references assess only the covered domain, not all possible inputs.

The diode law adds an explicit 512 prepaid work credits per record before reading its law parameters and terminals; ordinary existing structural/evaluation work and owner accounting still apply. The law uses bounded scalar scratch, and the actual evaluator continues to hold/release typed F/J scratch and atomically publish the outputs. Cancellation and refusal do not publish a partial evaluation. Logical accounting is not wall time or process RSS.

## Reproduce

The default native runtime feature includes this API.

```sh
cargo test --locked --offline --release --lib native_mna_evaluation_public_mixed_diode -- --test-threads=1
```

Public example: one node at zero potential, R=2 Ω to ground, diode Is=1 A/nVt=1 V to ground, independent current source −0.5 A to ground. Source topology [0,0,1,MAX,MAX, 6,0,1,MAX,MAX, 2,0,1,MAX,MAX] and packed parameters [2,1,1,−0.5]. The test uses the same `bind_native_mna_source_v1`, `compile_native_mna_structure_v1`, and `evaluate_native_mna_v1` operations, checks actual residual −0.5 A, differential J=1.5 S, structural pointer owner reuse and authorized work 23 + 3×272 + 512. This is not a solution of the nonlinear equation.

Actual Linux debug evidence: independent V 46 cases (36 admitted, 10 typed refusals), 16 scaled-pair checks plus packed-input and structure-reuse checks; R 5/5; public mixed F/J smoke passed. A separate actual 100,000-node mixed resistor/diode evaluation uses 200,000 genuine records, 300,000 packed parameter words, four nonzero bias values −1, −0.5, 0.5, 1 and 100,000 structural/numeric nonzeros. Debug and O3 both passed the independent MP150 rounded F/J reference checks; observed maximum scaled F/J error zero at these four values, tracked numeric resident peak 21,600,008 bytes, work 127,799,477 credits, payload 11,200,000 bytes, actual cleanup. This is not a proof of the exact authored law for arbitrary inputs, process RSS, or speed comparison. Full Linux quality passed: 1,169 default and 1,207 four-feature expanded tests, 0 failed and 25 ignored in each, 49/49 acceptance, strict default/expanded/no-default Clippy and actual offline WASM/Node. The final detached optimized artifact passed all 24 scoped old/new filters and both independent D1a/N0c numerical scores. The prior numerical integration oracle retained 117 state and 105 plan raw records byte-identically; supervised actual 100,003-node prior nonsymmetric DC solve max absolute error 3.55e−15. Previous N0c remote standard and opt-in CI passed. Current D1a remote CI awaits this source commit. No measured runtime superiority, MATLAB equivalence, rank or general Newton/DAE convergence is asserted.

## 中文说明

D1a 将双端口静态 Shockley 二极管接入同一套已认证原生 MNA 源、不可变结构 CSC 及元件残差/雅可比评价，与现有 R/V/I/VCCS 元件共用结构与戳累加机制，不新增专用求解器。

每个拓扑记录仍为五个 U64：(kind, from, to, sense+, sense−)。二极管 tag=6，未使用的 sense 字均为 U64::MAX；端子有效、互异。参数按记录顺序紧密排列，R/V/I/VCCS 每元件一项，二极管两项 [Is(A), nVt(V)]，二者均须为有限严格正数。使用真实不可变参数 pin，不复制为影子设备数组。普通路径不设置旧的固定偏压、饱和电流、热电压或器件数量工程上限；实际机器表示、资源准入与算法算术检查仍构成合理边界。

电压差 v=V(from)−V(to)，电流 I=Is·expm1(v/nVt)，正向由 from 指向 to；解析微分电导 g=(Is/nVt)·exp(v/nVt)。非接地端子残差累加 +I 和 −I，雅可比按真实端子关系加入带符号 g。零偏压电流为零但微分电导仍非零（须可表示），结构触点不因此消失。数值零紧凑化及不确定抵消拒绝沿用 N0b。源绑定与评价均使用真实变长参数偏移；旧的仅线性 DC compile 接口不接收 tag=6。

普通算术采用补偿电压差/偏压商、近零 expm1 和指数/尾数缩放，避免中间指数或 Is/nVt 单独溢出或下溢就误拒后续可以表示的结果。但不保证所有数学上可表示的组合均能通过当前算法。电压差、偏压商、指数缩放、电流与微分电导实际算术失败，以及非零擦除均有类型化拒绝，不钳位指数、不捏造微分电导下限、不静默降级。

这是普通 binary64 计算路径，调用平台 exp/expm1，不是超越函数逐位精确认证。未来更快实现与高保证/验证型 profile 须独立规范、实测和验证；当前 API 并未提供未来验证 profile。残差 `residual_sum_error()` 只覆盖已舍入戳的累加误差，不覆盖二极管模型公式的全部计算误差；雅可比累加校验也不证明精确模型值。独立高精度对照只证实已测范围。二极管评价在实际读取模型参数和端子之前额外预付 512 工作量，仍共用原生资源/取消与原子发布；无隐藏数组、失败不返回部分结果。逻辑驻留或工作账目不等于真实 RSS 或耗时。

公开测试混合 R=2 Ω、Is=1 A、nVt=1 V 二极管和 −0.5 A 电流源，零电压迭代，验证实际 F=−0.5 A、J=1.5 S、结构所有者复用及工作量。命令见英文段落。不是非线性方程求解。

Linux debug 实际证据：独立 V 46 项（36 接受/10 类型拒绝）、16 组缩放配对及紧密参数/结构复用检查，R 5/5，公开混合 F/J 通过。另有真实十万节点、20 万电阻/二极管记录、30 万参数、四种非零偏压 −1、−0.5、0.5、1 及十万非零结构和数值坐标的混合评价；debug 与 O3 均通过独立 MP150 舍入 F/J 对照，该四值最大缩放 F/J 差为零、受追踪数值驻留峰值 21,600,008 字节、工作量 127,799,477、输入载荷 11,200,000，真实所有权释放。不是任意输入的精确模型认证、进程 RSS 或速度比较。完整 Linux 默认 1169/扩展 1207 各零失败、25 忽略，49/49 验收、严格默认/扩展/无默认 Clippy 以及实际离线 WASM/Node 全过；最终实际 O3 独立 24 类新旧验证与 D1a/N0c 两套独立数学评分全过。旧数值对照 117 状态/105 计划逐字节一致，监督实测原100003节点非对称 DC 求解最大绝对误差3.55e−15。上一 N0c 远端标准/扩展 CI 均绿，本次 D1a 远端待验。当前不宣称普适非线性收敛、秩、DAE、MATLAB 对等或性能领先。
