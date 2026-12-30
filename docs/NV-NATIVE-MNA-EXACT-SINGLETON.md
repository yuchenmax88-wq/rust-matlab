# Native MNA: explicit exact-original singleton direction profile (N1c1)

## Public contract

Both `NativeMnaCorrectionPolicyV1` and `NativeMnaNonlinearPolicyV1` require an explicit `direction_profile`:
`NativeMnaDirectionProfileV1::Unprojected` preserves the ordinary shared audited GMRES path;
`ExactOriginalSingleton` selects the same existing exact singleton proof over original represented CSC coordinates.
There is no silent fallback, new numerical backend or relaxed original audit.

The selected path retains the actual negative residual owner alongside the original CSC and normalized solver views.
It applies a proof only when a singleton coordinate is forced by exactly representable multiplication,
subtraction and division. Multiple inconsistent exact proposals refuse; a rounded product alone is not proof.
Only changed coordinate words trigger a real normalized residual recheck, and the existing strict
original represented center-equation audit still follows. The same solver direction may participate
in the existing damping loop without a new solve.

The optional `GmresExactProjectionReceiptV1` carries actual sweeps, proved/changed columns,
authorized work, actions, recheck and final normalized residual bits. Nonlinear receipts/errors
preserve the last genuinely completed projection when available; initial tolerance and pre-proof
failures are not falsely labeled projected. Projection work and temporary retention are accounted
through the existing real owner and work ledger. The selected proof reuses existing scratch,
not a duplicate numerical allocation. Sequential ordinary, exact proof and residual-recheck
metadata roles are separately bounded; the generic 8192-byte shell is unchanged.

## Evidence

Public test: `cargo test --locked --offline --test native_mna_exact_projection_scale_v -- --nocapture --test-threads=1`.
A 100,000-node diagonal J=I circuit contains 200,000 genuine R/I records and an exact norm-512 RHS.
The ordinary and explicitly selected solutions agree; selected proves 100,000 columns in one sweep,
with no changed coordinates or recheck; actual proof authorization 2,200,001 and actions 500,783.
An analytic grounded BE-inductor case uses a tiny dyadic anchor and a deliberately loose global
linear tolerance: ordinary original audit refuses; selected proves two coordinates, changes both,
rechecks and passes the same strict original audit. The represented equation and fixed history
are tested, not physical time integration.

Independent mathematical verification uses exact rational checks on the actual pinned CSC/RHS
and before/after solution words. Seven proof cases cover anchored/no-change/changed/no-anchor,
nonrepresentable quotient, Initial and BDF2. Actual conflict and nonlinear mixed original strict
case are also checked. Independent resource tests cover retained genuine pin identity,
authorization/actions, no fallback, capacity one-short, competing work and cancellation.

Linux evidence: full default quality 1,177 passed, zero failed, 25 ignored before adding the two public tests; both new tests also passed debug and O3 separately. Four-feature expanded test 1,217 passed, zero failed, 25 ignored (includes new tests). Strict default/no-default/expanded Clippy, 49/49 acceptance and actual offline WASM/Node (17 FFT vectors, 8,074 bitwise components, zero network calls) passed. Detached V4/R6 actual debug/O3 passed; numerical records byte-identical, both independent scorers passed, including genuine conflicting exact proposals and strict mixed nonlinear success with five directions/six trials. Compiled maximum correction metadata role 7,808 bytes, no shell increase. Prior independent optimized numerical records remain byte-identical (N1b 103, N0c 16, D1a 46, D2 14, D3c 45). No fair MATLAB benchmark.

Scope: represented-equation direction and bounded nonlinear iteration only. This is not general
coupled refinement, a complete physical acceptance/time-advance API, arbitrary DAE convergence,
or a MATLAB speed/equivalence claim. General coupled residual refinement remains future work.

## 中文说明

两类公开策略必须显式声明 `direction_profile`。Unprojected 是原普通 GMRES 路径；
ExactOriginalSingleton 复用同一求解器的原坐标精确单例证明。真实原始负残差、
原 CSC 与归一化视图同期保留，仅在精确乘、减、除能证明坐标时修改。冲突明确拒绝；
数值变化必须真实复查归一化残差，原方程严格审计不得省略。不存在隐式回退或第二求解器。

公开收据记录真实扫描次数、证明/变化列数、预付动作、复查及最终范数；非线性终态或失败
只记录真正完成的证明。普通求解、后续证明及残差复查实际生命周期分别计价，
原8192字节资源壳未放宽。无新数值分配，只保留既有负残差所有者。

公开十万节点、二十万 R/I 器件算例实际证明十万列，一次扫描，原值不变，
证明授权2,200,001、动作500,783；微小 BE 电感锚点算例在普通审计严格拒绝后，
显式策略证明并修改两坐标，真实复查和原方程审计通过。独立数学核对真实 CSC、RHS、
坐标前后位值；独立资源覆盖保留 pin、容量、竞争收费、取消、无回退，并保留真实冲突拒绝。
实际 Linux 完整默认1177通过/0失败/25忽略（另新增公开 debug/O3 各2通过），四项扩展1217通过/0失败/25忽略；默认/无默认/扩展严格 Clippy、49/49和实际离线 WASM/Node 通过。独立 V4/R6 debug/O3 均通过，原始数值记录逐字节一致；两套评分均通过，含真实精确冲突与严格混合非线性五方向六试步的成功。实际编译最大修正元数据角色7808字节，未提高8192壳。旧 N1b 103、N0c 16、D1a 46、D2 14、D3c 45 条独立优化数值记录逐字节一致。仅声明表示方程和有限非线性控制范围，不声称时间推进、完全物理认证或 MATLAB 对等/性能。
