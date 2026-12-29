# Native passive RLC transient host (T1)

[中文说明](#中文说明)

T1 is an experimental typed Rust host API, enabled by the default
`runtime-scalable-value-experimental` feature. It is not a new parser,
a second simulation engine, a new CLI, a desktop feature, or a stable release.

## Public model and state

The four operations on a job are
`bind_native_rlc_source`, `initialize_native_rlc`,
`prepare_native_rlc_be`, and `step_native_rlc_be`.
The source borrows three actual same-job immutable native pins:
topology `u64` records, (F64) SI parameters, and (F64) initial values.
Each device has five topology words (kind, from, to, sense+, sense−);
supported kinds are 0 resistor, 1 independent constant voltage source,
2 independent constant current source, 4 capacitor, 5 inductor.
Node indices are 0..nodes−1, ground = nodes; the unused sense fields
must both be MAX. R/C/L values must be positive; R/V/I initial values
are canonical +0. Capacitor voltage and inductor current are signed
from-to initial quantities. The unknown vector has node voltages followed
by voltage-source and storage branch currents in original device-record order.

Initialization solves the represented constraints, including the physical
initial storage state. The prepared fixed-step BE plan owns original
canonical CSC pointers, row indices, represented values, row scale and
normalized values; no numeric refactorization is asserted. An accepted
initial state and a matching source are required for preparation.
Each subsequent step constructs the actual history RHS, using the same
immutable plan and authenticated previous state; it publishes a distinct
accepted state only after all checks. Identity includes actual owner IDs
and bound source dimensions; different plans and invalid histories refuse.

The sufficient passive rank gate checks represented companion structure,
conductance symmetry/dominance, constraint loops and grounding/anchoring.
A mathematically valid circuit outside this sufficient proof domain can
be refused. Resource admission follows actual native ownership plus
the existing job/context policies; no fixed educational node/device count
is introduced here, but this is not unlimited hardware or convergence.

## Single numerical path and acceptance

T1 reuses shared native physical device stamps, signed storage readings,
and residual finalization, as well as the native restarted CSC GMRES
implementation. It does not introduce another integrator or hidden
second solver. The original represented equation is retained alongside
the row-normalized equation, with one canonical original CSC validator.
Nonfinite values, unproved rank, underflow erasure, numerical breakdown,
missing convergence, physical imbalance, resource exhaustion and
cancellation remain explicit refusals.

For a BE step the prior-state receipt records whether the genuine
accepted state satisfies the **entire represented original equation**
under conservative exact dyadic product/subtraction proof. Only a proof
plus an actual normalized residual meeting the unchanged GMRES tolerance
permits a prepaid copy of that state into the new candidate. Otherwise
ordinary GMRES begins from actual +0, with work/progress charged for
what happened. Zero iterations in an accepted equilibrium receipt do
not mean no work or skipped validation.

A bounded generic singleton-row policy on the original CSC may prove
individual exact represented coordinates, including genuine zero flows.
It never overwrites a proved coordinate, never snaps a near-zero value,
and refuses conflicting exact proposals. A changed candidate is checked
by the same actual normalized residual. Both policies reuse private
solver scratch and report explicit work, action, and residual receipts.
The shared ordinary GMRES/DC path has no such policy.

Before a native state can be published, the single private candidate must
also pass the original componentwise row residual, measured KCL,
signed storage/constitutive checks, and power balance. The BE interval
additionally audits signed source work, resistor dissipation, storage
changes and BE numerical damping; initialization reports no invented
energy interval. Neither accepted state nor plan is modified on failure.

## Reproducible public regression

```sh
cargo test --release --locked --offline --test native_rlc_public_smoke
```

The public integration tests use analytical synthetic circuits,
including a nonzero dyadic grounded RC equilibrium with actual zero
branch flow. Independent test evidence should be recorded against
the exact tested executable/source separately, not inferred from
the command above. No large transient performance, same-machine MATLAB
comparison, arbitrary nonlinear or switching topology, controlled
sources, adaptive stepping, event scheduling, general index DAE,
BDF2 typed-native API, full Simulink/Simscape or Windows GUI parity
is established by T1.

## 中文说明

T1 是默认特性 `runtime-scalable-value-experimental` 下实验性 Rust
宿主接口，不是新的解释器、第二个积分器、CLI/桌面功能或正式发布。
它支持正值 R/C/L 与恒定独立 V/I；源由同一任务的真实不可变拓扑、
参数、初值 Pin 组成。每个元件五个拓扑字，节点从 0 开始，参考地为
nodes，未用控制端口填 MAX。非参考节点电压在前，电压源及储能支路
电流按原始元件顺序排列。电容初始电压、电感初始电流按 from→to
定义，其余初值要求规范 +0。

初始化求解实际约束；固定步长的后向 Euler 计划拥有原始规范 CSC、
行尺度与归一化矩阵。各步使用真实历史 RHS 和同一计划，源身份必须
包含所有者及绑定维数，历史和计划必须相符。无固定教学节点/元件数，
仍受真实资源、表示能力和预算约束。被动秩证明是充分条件，不能证明
唯一性时明确拒绝，并非任意电路保证收敛。

沿用共享元件印章、物理读数、残差收尾和唯一原生 CSC GMRES。只有
真实前态严格满足整个原始表示方程，且实际归一化残差达到原有容差，
才预付复制到独立的新候选；否则仍从实际 +0 开始普通 GMRES。
通用单未知量行传播仅接受有精确证明的坐标，不按阈值将小量改零，
不覆盖已证坐标，冲突明确拒绝，修改后必须重新核验实际归一化残差。
两项策略均沿用私有工作区并明确报告工作量/动作/残差回执。

每次提交前，必须通过原始分量残差、实际 KCL、储能构成方程及功率
审计；BE 步另核验带符号的源功、阻性功耗、储能变化与 BE 数值耗散，
初始化不伪造能量区间。取消、资源不足或任何审计失败不发布新状态，
不修改旧状态/计划。该能力尚未证明大型瞬态性能、MATLAB 同机优势、
任意开关/非线性/受控源、变步长或事件、通用 DAE、
原生 BDF2 宿主接口、完整 Simulink/Simscape 或 Windows GUI 等价性。

## Independent Linux candidate evidence

At the source stage, the independently preregistered optimized execution
passed 32 trajectory records, five rank controls and four source-dimension
refusals; 16 additional projection states and 20 prior-gate states (15 BE
prior receipts) passed their independent scorers. The shared generic
projection and prior tests passed 14 and 10 cases, respectively. Eight
optimized resource test groups passed, including 66 original projection
action cuts, 124 prior-related cuts and six explicit hooks. The original
nonzero RC equilibrium failure is covered by a public three-step regression
without a tolerance change. This is a scoped Linux typed-host result, not
release-wide or MATLAB performance evidence.
