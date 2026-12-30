# Authenticated driven Backward Euler continuation (N2c2)

[English](#contract) · [简体中文](#中文说明) · [Driven Initial](NV-NATIVE-MNA-DRIVEN-INITIAL.md) · [PWL sampling](NV-NATIVE-MNA-DRIVE-PWL.md)

## Contract

A genuine accepted driven state now feeds one explicit Backward
Euler (BE) step using the same physical equation and accepted-state
transaction. Use the existing dedicated driven context and
`JobBudgetV1::accept_native_mna_driven_be_v1` with actual permit,
structure, guess, genuine bound program, genuine previous driven
state, finite strictly increasing target time and existing policies.
No supplied raw history, coefficients, step size or static conversion.
Current structure/guess and actual previous immutable pin/lineage
are authenticated first; the actual supplied program/source/structure
and all carrier generations must match the previous state's
stable authenticated program identity. New equal-valued
carriers or recompiled structures are not authority; rebinding
genuinely identical live pins is valid. Genuine earlier states
can branch. Child retains its real accepted x independently of
parent lifetime, with actual predecessor lineage and step.

Existing sealed time validation derives actual h once by a single
binary64 target-minus-prior operation. Each accepted call samples
exactly once at the validated target word, not a nominal step,
midpoint or averaged forcing. Real exact-knot borrow or one
tracked PWL output row is shared by every existing residual,
Jacobian, nonlinear trial and strict physical audit using the
same actual previous pin. No duplicate solver, separate stamp,
source substitution or history copy. Existing BE coefficient,
storage laws, tolerances, genuine resources and driven-only cursor
tariff remain unchanged. Temporary sample held through terminal
evidence and genuine x preparation then dropped BEFORE actual
publication work and final sequence commit. All failure/cancel
branches retain the prior and actual spent receipts, do not
consume the next lineage; sample outside range/Erasure refuses
before solve; lower coefficient error after actual sampling
honestly includes sample receipt and releases row. Existing
Initial, undriven and standalone sampled APIs unchanged.

Physical check uses actual signed source delivery, resistor and
storage laws, KCL and strict BE discrete energy. Source work is
h·P_delivered(target); actual storage energy change and discrete
BE damping retain the established strict identity. It is not the
continuous integral of PWL source power. Explicit low-level
endpoints may cross authored knots; no adaptive accuracy or
event handling claim. BDF2 with driven two-history lineage
requires a later independently verified step.

Observed dedicated BE proof roles
[11880, 12032, 11840, 18624, 14505, 6721, 11617, 16656]
(non-test x64) fit unchanged existing driven shell18,624.
The genuine lib-test prior driven array has maximum18,680 due to
test-only typed roles; same-build roles and quote remain exactly
unchanged. Generic8,192, ordinary nonlinear and transient scopes
are not widened. Actual scale depends on admitted resource
capacity, not a fixed engineering source limit.

## Verification

Independent debug and optimized (O3) V20 raw cases: 10 actual accepts and 10 typed
refusals, including genuine corrected two/eight-branch examples,
signed mixed sources, nonuniform target, discrete crossed knot,
strict physical veto, authentic predecessor/program failures,
actual sample/low step refusal and retries. Actual private
observer verifies one sampled row/owner identity across two actual
evaluations, terminal/physical, and actual prior pointer/lineage
and retained F/J/CSC identity. Actual 263 debug/O3 numerical raw lines match exactly. Independent R8 groups include
actual 100,000 RC banks/200,000 genuine prior unknowns,
actual same-owner alias and siblings, real coefficient failure
after sampled row and cleanup, true resident/work competing
caps and cancellation. Original R3 Initial raw10+138, old
constant accepted6, exact9, PWL176, R driven role1/old role3/
exact11/accepted57 unchanged. Public genuine 100,000 nodes
with R=C=1, actual sampled I(0)=1, I(1)=2, I(2)=3,
original base I=7; accepted Initial v=0,iC=1,
BE t1 v=1,iC=1, then t2 v=2,iC=1. At t1 source power
200,000 W, resistor and capacitor each100,000 W; source
work200,000 J, resistor100,000 J, stored energy change50,000 J,
BE damping50,000 J, energy balance and KCL zero.
Prior accepted token can be dropped after new child, and the
next exact endpoint uses genuine history. This is actual
discrete physical acceptance, not universal numerical accuracy
or comparative performance.

Public reproduction:
```sh
cargo test --locked --offline --test native_mna_driven_be_public_v -- --nocapture
cargo test --locked --offline --test native_mna_driven_be_public_v -- --ignored --exact public_driven_be_100k_nodes --nocapture
```

Linux complete default 1,192 and expanded 1,230 tests passed,
zero failures and 34 explicit ignored cases (new 100,000-node
public example exercised independently). All previous 1,262
expanded test names remain, with exactly two new public BE tests.
Strict formatting and three strict Clippy configurations,
49/49 independent acceptance, optimized CLI, offline WASM/Node
(17 FFT vectors, 8,074 bitwise components, zero network) all
passed. CLI/HTML/WASM bytes match the previous build. Exact N2c2 [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52807095594) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52807095758) passed.

## 中文说明

N2c2 在同一真实时变源求解事务上完成后向欧拉单步推进。
输入必须为真实驱动接受前序，验证前序数值所有者、实际来源结构和
完整驱动表代际；同一真实数据重新绑定可使用，内容相同的重新导入
不能代替真实身份。显式目标时间，只计算一次目标减前序时刻的
步长，实际采样只进行一次，所有方程、校正试验与物理审计共享
该样本和真实历史。成功后真实子状态保存前驱谱系并独立保留x，
前驱可释放；临时插值行先释放，再真实提交谱系，失败不耗用下一号。

严格原有BE离散储能、阻尼、源功与电流定律不变。源功为终点功率
乘实际步长，非连续积分，不宣称跨插值节点时的自适应精度。
驱动专用正常构建角色最大18624字节不变，测试构建原18680不变；
通用8192及旧路径角色仍不变，无固定工程数量上限。
独立调试与O3数值20例（10接受/10拒绝）、资源8组、实际采样与历史
指针观测，旧原始收据全一致，调试/O3 263行数学原始结果一致。真实10万RC节点/20万历史未知量：
t0实际接受初始状态v0，t1由时变源插值推进v1，t2精确节点推进v2；
t1源功200000J、电阻耗能100000J、储能增量50000J、离散阻尼50000J，
KCL及能量平衡误差为0。当前仅BE离散推进，后续BDF2双历史、
自适应与事件需各自验收。

Linux完整默认1192、扩展1230项通过，0失败、34明确忽略（新增10万节点单独实跑）；保留上一版1262个扩展测试名称并新增2项BE公开测试。严格格式、三配置Clippy、49/49独立验收、优化CLI、离线WASM/Node（FFT17组、8074位级分量、零网络）通过。CLI/HTML/WASM与前版一致；当前提交[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52807095594)和[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52807095758)均通过。
