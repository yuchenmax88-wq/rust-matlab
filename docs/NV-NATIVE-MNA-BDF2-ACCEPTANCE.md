# Authenticated native MNA BDF2 continuation (N1d1c)

[English](#contract) · [简体中文](#中文说明) · [Backward Euler](NV-NATIVE-MNA-BE-ACCEPTANCE.md)

## Contract

`JobBudgetV1::accept_native_mna_bdf2_v1` accepts a genuine transient permit,
authenticated packed structure and guess, two immutable previously accepted
states, explicit target time and existing nonlinear/GMRES policies/cancellation.
It uses the same private acceptance transaction, F/J evaluation, nonlinear
terminal and strict R/V/I/C/L physical audit as Initial and Backward Euler.
No separate integrator or raw caller-specified history/step is introduced.

Each historical state must be genuinely bound to the same actual origin job,
context, source and structure/branch-kind owner generations; the preceding state
must have been accepted by BE or BDF2. Its actual immediate predecessor lineage
must be the older state's lineage, with consecutive step indices and ordered
sealed times. Equal content, time, step or numerical owner does not replace
lineage. A wrong pair is refused before numerical work. Genuine siblings may
branch from an authentic pair; no mutable global head is imposed.

The given finite target must strictly advance the preceding accepted time. The
new step is computed once as the represented binary64 difference; the previous
step comes solely from the previously accepted state's sealed bits. The existing
coefficient provider governs the actual ratio domain [0.5,1.5], reciprocal and
representability checks. Equal **raw** step words choose the fixed-grid BDF2
G-energy identity; unequal raw steps use the distinct variable-grid energy audit,
even if a rounded ratio could coincide. Actual represented residual tolerance
and the physical audit on the same retained converged evaluation are both
required. This checks the discrete laws, not continuous-time integration error.

The accepted state retains actual target/step words, incremented step index,
actual preceding lineage and owned numerical pin. The BDF2 receipt's compact
wrapper preserves both authenticated history lineage IDs even if numeric owner
IDs coincide. The child owns its pin independently of the two historical state
borrows; histories may be released when no longer required. An adequate guess
is genuinely repinned, a corrected candidate transfers ownership. Failures and
cancellation preserve the actual parents and do not consume a lineage or expose
a partially accepted child. Initial and BE receipt layouts and behavior are
unchanged, and BE can continue a genuinely accepted BDF2 state.

## Resource and failure evidence

The two separate actual 64-credit wrapper pools remain, with publication paid
only after true physical success and repin/move. Actual coefficient work is
16 credits for equal raw steps and 24 for unequal, once per actual evaluation
or nonlinear trial, not a duplicated coefficient computation. Physical audit
authorization is (16+640)d+3p+1 for equal raw steps, (16+512)d+3p+1 for unequal,
with genuine ordered whole-action refill, d authored devices and p nodes.
Actual immutable history pins are already live; aliases deduplicate actual
input ownership without manufacturing extra history owners. On the measured
x64 debug and optimized builds, the dedicated actual metadata role maximum is 16,016 bytes,
prior nonlinear 11,080 bytes and generic 8,192 bytes remain unchanged. These
are host metadata roles, not model scale limits. Typed errors retain actual
sealed/partial work and true lower cause.

## Verification

Independent debug and optimized (O3) V: 17 frozen numeric/refusal cases (8 accepted, 9 refused),
plus genuine two-history pair authority, actual same-owner sibling rejection,
source/structure/job/context collision, and no skipped lineage. Nonzero equal
and unequal RC, LC and one genuinely corrected eight-node system with exact
normalized correction, raw-step differences, target overflow and ratio
boundary/refusal; exact prior Initial+BE five-chain 20 raw lines. Independent
R (debug/O3): nine true resource groups and 39 prior raw lines byte-matched, including
both actual history pointers/roles, alias/drop semantics, distinct owners,
coefficient tariffs, cancellation/retry, actual work/slot competition, scope
quotation and exact physical acceptance. Both old public routes remain intact.

Public reproduction:

```sh
cargo test --locked --offline --test native_mna_bdf2_acceptance_public_v -- --nocapture
cargo test --locked --offline --test native_mna_bdf2_acceptance_public_v -- --ignored --exact public_bdf2_acceptance_connected_100k_rc --nocapture
```

The actual connected RC network starts with accepted Initial, advances BE, then
accepts BDF2 through the genuine consecutive pair with history/guess aliases.
It releases both histories and retains the child. 100,000 nodes, 200,000 real
unknowns, 299,999 authored device records, exact source/resistor endpoint power
99,999 W, stored energy 125,000 J, lineage 3, ledger tracked peak 62,399,856 bytes,
accepted BDF2 step work 320,906,102 credits. Debug and O3 scale raw records match. This is a scoped equilibrium step,
not arbitrary large nonlinear convergence, adaptive stepping, general DAE
reliability or performance comparison with MATLAB.

Full Linux gates: default 1,188 and expanded 1,226 passed, zero failed,
30 ignored; strict fmt and Clippy (default, no-default, four-feature union),
49/49 numerical acceptance, actual optimized release CLI and offline WASM/Node
(17 FFT vectors, 8,074 bitwise components, zero network). [Standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52782620967) passed, [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52782622672) passed.

## 中文说明

N1d1c 接入认证双历史的真实 BDF2 推进：当前源/结构及两个实际已接受
状态须属于同一真实任务、上下文与来源/结构所有者世代，前状态必须是
BE/BDF2 且其真实前驱谱系正好等于较早状态，步号连续、时间有序。即使
数值所有者、时间、步号相同，也不能以另一个分支替换真实前驱。错误配对
先于数值工作拒绝。由目标时间一次求表示步长，上一步长只由已封存原始
位提供；复用原比例域、倒数、可表示性检查及同一 F/J、非线性终态和严格
物理审计。原始步长位相等才采用定步长G能量，位不等采用变步长能量审计。

接受状态保持真实所有权、步号、时间及谱系。BDF2紧凑收据保存两个真实
历史谱系；同一数值所有者仍可属于不同真实谱系。历史父状态在不再需要后
可释放，子独立拥有数值pin；失败/取消无谱系消耗或部分状态。原Initial及
BE接口与行为不变，BE可承接BDF2状态。真实两阶段64费用，原系数费等步长16、
不等24、原物理费用与资源约束延续；实际专用元数据壳16016字节，不是模型
规模限制。

调试与优化构建均通过独立数值17例（接受8、拒绝9）、真实配对身份、资源9组、旧Initial/BE59条
原始对照一致。实际连通10万节点、20万未知量、299,999器件的RC平衡态
从真实Initial经BE到BDF2，功率99,999 W、储能125,000 J、谱系3、跟踪峰值
62,399,856字节。不是任意大规模动态收敛、自适应、一般DAE或MATLAB性能的
承诺。Linux全量门禁默认1188、扩展1226项通过，0失败、30忽略；严格格式、三配置Clippy、49/49数值验收、优化CLI及实际离线WASM/Node（FFT17、8074位级对照、零网络）通过。[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52782620967)通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52782622672)通过。此阶段为下一步处理真实时变驱动、事件和误差控制提供统一状态/历史
基础。
