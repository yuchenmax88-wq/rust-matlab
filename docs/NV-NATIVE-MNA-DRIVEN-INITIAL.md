# Authenticated driven Initial acceptance (N2c1)

[English](#contract) · [简体中文](#中文说明) · [PWL drive program](NV-NATIVE-MNA-DRIVE-PWL.md) · [Constant-source accepted states](NV-NATIVE-MNA-BE-ACCEPTANCE.md)

## Contract

The genuine immutable authored V/I drive program now reaches the
same native MNA Initial residual/Jacobian evaluator, nonlinear
controller, final strict physical audit and accepted-state
transaction. It is not an independent solver or a new device law.

Use the dedicated actual context/permit returned by
`create_native_mna_driven_context_v1` (quoted by
`quote_native_mna_driven_context_v1`), then call
`JobBudgetV1::accept_native_mna_driven_initial_v1` with the actual
structure, initial guess, genuine program, explicit finite initial
time and existing GMRES/nonlinear policies. Genuine context, job,
source and structure identities and all actual program carriers
are authenticated before sampling. Matching numerical content
does not substitute for real source/structure generations. The
accepted token is a private driven state wrapper with actual x pin,
accepted lineage and stable actual program descriptor; it cannot
be converted publicly to the undriven history token.

Exactly one genuine PWL sample at the sealed initial time is used
during actual initial evaluation, every controller trial and
terminal physical audit. Exact target uses the real immutable
borrowed row; interior target obtains one genuine tracked output
row by the existing exact dyadic provider. Shared evaluation,
correction and physical logic carry a private authenticated sample
identity and actual retained view, not reconstructed numeric values.
The original parameter table is never mutated, cloned or rebound.
A selected V/I record uses the actual sampled scalar; unselected
records preserve their authored values. A single ordered cursor
walks the actual source records once per evaluator/audit traversal,
with driven-only actual work tariff 8 per authored record before
source data access. Existing stamp and physical-law tariffs hold.
The static/undriven paths stay in the zero-sized private lane and
retain their previous public evidence and observed role sizes.

The existing physical audit checks actual final KCL, prescribed
signed source voltage, storage law and signed source delivery
against the same sampled data. Similar values in another program
cannot authorize the evaluation. Both represented convergence
and strict physical acceptance are required. Actual corrected
output is moved; adequate output retains the genuine original
owner through a repin. Temporary owned PWL row is released
after terminal evidence/accepted x preparation and BEFORE final
publication work/lock/lineage mutation. A cancel/error on that
path never commits a fabricated accepted state or consumes the
next sequence. The completed sample receipt records the historical
owner even after it is released, not a live retained row.
Outside-domain and nonzero-round-to-zero sample failures stay
typed with real partial work and do not invoke the solver.

The dedicated driven metadata roles are measured by typed
actual simultaneous lifetimes; observed x64 maximum 18,624 bytes,
old nonlinear 11,080 / transient 16,016 and generic 8,192
remain unchanged. This logical role accounting is not process
RSS or time measurement. No engineering fixed source count ceiling
is introduced.

## Verification

Independent debug and optimized (O3) numerical 14 cases (9 accepted including one
actual corrected solve, 5 typed refusals), authority and real
100,000-source scale; separate actual HRTB observer verified one
same sample identity/row pointer through two actual F/J evaluations,
terminal and physical audit. Actual debug/O3 138 raw driven numerical result lines match exactly. Resource 9 groups include real
competing cap, cancellation, temporary owner release, scope and
old role comparisons. Old V accepted 6, exact-drive 9 and PWL 176
raw lines; R exact-drive 11, accepted-state 57 and role 3 lines
all identical. A public real 100,000-node resistor/current network
uses sampled I=1.5 A (authored I=7 A), R=2 Ω, x=3 V,
exact total source and resistor power 450,000 W, zero KCL and
balance; after the accepted token retains the same x owner,
the caller can drop the guess without invalidating it. Explicit
100k scale is not a blanket performance claim.

Public reproduction:
```sh
cargo test --locked --offline --test native_mna_driven_initial_public_v -- --nocapture
cargo test --locked --offline --test native_mna_driven_initial_public_v -- --ignored --exact public_driven_initial_100k_sources --nocapture
```

This is an Initial accepted point at an explicit time, not a
time-advance controller or an integrated trajectory. The next step
extends the same acceptance path to a genuine prior driven state
and Backward Euler; BDF2 and adaptive/event scheduling follow
independent gates.

Linux full default 1,191 and expanded 1,229 tests passed (zero
failures, 33 explicitly ignored; the new 100,000-node public case
ran separately). The expanded test-name inventory retained all
1,260 prior names and added two public driven Initial tests.
Strict formatting, three strict Clippy configurations, 49/49
independent acceptance, optimized CLI, and offline WASM/Node
(17 FFT vectors, 8,074 bitwise components, zero network) passed.
Actual CLI/HTML/WASM artifacts are byte-identical to the preceding
build. The final test-only Clippy adjustment names the same
six-reference observer tuple and uses the same public pair
assertion with explicit remainder validation; independent
optimized arithmetic and role evidence precedes this mechanical
test-only change. Exact N2c1 [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52801828854) passed; [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52801829063) passed.

## 中文说明

N2c1 将真实时变独立V/I驱动表接入同一原生MNA初始方程、
非线性校正、严格物理审计和接受状态事务。不另造求解器、不复制
设备定律或修改原始源参数。显式专用上下文许可，真实来源/结构/记录
及表格所有者代际认证；相同数值不等于相同真实来源。

一个目标时间只采样一次，精确点借用原表，区间点形成一个真实计费
插值行，所有实际F/J、校正试验及终态物理审计共享同一采样身份。
同一单调游标按源记录顺序读取：每设备原计费后实际追加8，
仅替换选定V/I源幅值；其余元件按原参数和同一方程处理。
代表方程容差与严格物理审计均通过才接受。临时插值行先释放，
然后才进行真实Publish及谱系提交；任何失败不消耗下一谱系。
原静态接口、所有权、旧资源角色和原始收据不变。实测驱动专用角色
最大18624字节，旧非线性11080、瞬态16016、通用8192不变。

独立调试及O3共14例（9接受，其中真实校正1例；5拒绝）、资源9组、
真实采样身份HRTB观测以及10万路源通过，旧原始记录完全一致，调试/O3的138行驱动数值结果也完全一致。
公开10万真实节点实例中R=2Ω，实际采样1.5A（原始幅值7A），
电压3V，总源功率和电阻功率450000W、KCL及功率平衡误差为0；
临时行释放，同所有者接受状态在原guess释放后依然有效。
此阶段只完成带真实时变源的初始状态接受，下一阶段同一路径接入
真实前序状态的BE推进，尚不称已经完成时变全过程、自适应或事件。

Linux全量默认1191、扩展1229项通过，0失败、33明确忽略（新增10万节点单独实跑）；全量保留上版1260个测试名称并新增2项公开驱动Initial测试。严格格式、三配置Clippy、49/49独立验收、优化CLI、离线WASM/Node（FFT17、8074位级分量、零网络）通过。CLI/HTML/WASM前后字节一致。最后Clippy调整仅给测试观察器相同六引用元组命名并显式检查公开测试元组余数，优化数值和角色证明来自该机械测试修改前，产品计算路径不变。N2c1 [标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52801828854)通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52801829063)通过。
