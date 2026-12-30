# Authenticated native MNA accepted Initial state (N1d1a)

[English](#contract) · [简体中文](#中文说明) · [Shared physical audit](NV-NATIVE-MNA-PHYSICAL-AUDIT.md)

## Contract

The dedicated `quote_native_mna_transient_context_v1` and
`create_native_mna_transient_context_v1` issue one non-cloneable transient
permit associated with the actual resource context. With that permit,
`JobBudgetV1::accept_native_mna_initial_v1` accepts an authenticated packed
MNA structure, genuine iterate pin, caller-supplied finite initial time,
GMRES policy, nonlinear policy and cancellation flag. It returns an immutable
accepted state with its actual owned iterate pin and a typed acceptance receipt.
No accepted state can be reconstructed from a receipt or arbitrary history.

One shared nonlinear terminal controller retains the actual converged evaluation
and candidate; it serves the existing public solver and the new acceptance
transaction. The old public nonlinear outcome is unchanged and does not acquire
a physical audit. Initial acceptance requires both represented residual tolerance
and the strict R/V/I/C/L authored physical audit (KCL, prescribed storage, source
laws, signed power and energy) on that exact retained evaluation. A permissive
nonlinear tolerance cannot bypass physics. Unsupported devices are refused at the
physical stage if the solver reaches it. No repeated evaluation at the terminal,
no alternate solver, no hidden retry, and no global uniqueness or accuracy claim.

A satisfactory guess is repinned through the real same-job deduplication path;
a corrected candidate transfers its genuine numerical owner. Intermediate
residual/Jacobian owners are released. The accepted state's descriptor binds
source and structure/branch owner identities, actual iterate owner and capacity,
private lineage ID, Initial mode, step index zero, and finite initial time as
exact binary64 bits (including signed zero). Step size and predecessor are absent.
Two authentic roots can share an iterate owner and still have distinct lineage
IDs. Final admission, job health and candidate binding occur before lineage
commit; failure/cancellation never exposes a partial token or consumes a key.

## Resource and failure evidence

Identity binding spends no numeric work; shape/domain validation remains in the
shared evaluator. Initial time/counter validation and publication each use a
separate bounded 64-credit real pool; publication is not paid speculatively.
The receipt records both pools, actual initial evaluation, nonlinear receipt,
physical audit and actual repin/move disposition. Typed errors record only the
completed stages and real partial lower or active wrapper work. No fake ownership,
reservation, or fixed scale ceiling is introduced. On the measured x64 build,
the dedicated transient maximum metadata role is 15,928 bytes, the prior
nonlinear shell stays 11,080 bytes and the generic shell stays 8,192 bytes. These
are measured host metadata roles, not matrix or model size limits.

## Verification

Independent debug and optimized (O3) V: 22 cases (10 actual accepted, 12 typed refusals), including
nontrivial corrected acceptance, signed source power, strict veto after loose
represented tolerance, time nonfinites, and lineage rollback. Independent debug and optimized (O3) R:
8 groups for actual scope, capacity/slots, work competition, authentication,
real pointers, repinning/move, cancellation and sequence rollback. The prior
public controller's 15 V and 40 R raw records match the pre-change baseline.

Public reproduction (use the default feature set):

```sh
cargo test --locked --offline --test native_mna_initial_acceptance_public_v -- --nocapture
cargo test --locked --offline --test native_mna_initial_acceptance_public_v -- --ignored --exact public_initial_acceptance_connected_100k_rc --nocapture
```

The synthetic connected RC network uses 100,000 nodes, 200,000 unknowns and
299,999 device records with actual off-diagonal entries. Exact endpoint power
99,999 W and stored energy 125,000 J; tracked peak 62,399,856 bytes and measured
acceptance work 205,906,870 credits. Debug and O3 raw scale records match. This is an accepted equilibrium Initial state,
not a time advancement, general DAE guarantee, hardware-scale limit or performance
comparison with MATLAB.

Full Linux gates: default 1,184 and expanded 1,222 tests passed, zero failed,
28 ignored; strict formatting and Clippy (default, no-default and four-feature
union), 49/49 numerical acceptance, actual optimized release CLI and offline
WASM/Node (17 FFT vectors, 8,074 bitwise components, zero network). [Standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52772475054) passed; [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52772474915) passed.

## 中文说明

N1d1a 完成真实物理初始状态接受接口：通过专用资源上下文和唯一可变
permit，认证真实源、结构及候选值，沿用统一非线性求解控制器，在实际
收敛评价上执行原有严格物理审计。即使放宽表示残差容差，也不能绕过
KCL、源及储能规律。初值合格则重用同一真实数值所有者；经过校正则
转移真实候选所有权，释放临时残差和雅可比。输出不可变状态含独立谱系、
真实来源和所有者、有限初始时间位模式、步号0；同一数值所有者可以对应
不同根状态。失败取消不消耗谱系，不产生部分成功。

时间验证与发布各真实计费64，保留阶段收据；专用实际元数据壳15,928
字节，原普通及非线性壳不变。调试与优化构建均通过独立数值22例（接受10、拒绝12）、独立
资源8组及旧55行原始结果一致。连通10万节点、20万未知量、299,999
器件的RC初始态实测功率99,999 W、储能125,000 J、跟踪峰值62,399,856
字节。以上不是动态时间推进、一般DAE收敛、规模上限、MATLAB兼容或性能超越的承诺。

Linux 全量门禁：默认1184、扩展1222项通过，0失败、28忽略；
严格格式、三配置 Clippy、49/49数值验收、优化发行 CLI、实际离线WASM/Node
（FFT17、8074位级对照、零网络）通过。[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52772475054)通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52772474915)通过。

下一阶段才以真实已接受历史和目标时间推进BE，随后接入认证BDF2双历史，
不引入独立积分器、伪造历史或固定工程规模上限。
