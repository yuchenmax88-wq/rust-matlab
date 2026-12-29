# Shared residual and linearization boundary (T2a)

[中文说明](#中文说明)

T2a consolidates the active native and parsed physical equations. It
adds no public transient method, parser, solver, device kind, source
waveform, UI function or compatibility claim.

## What changed

The existing physics context and method are now the single
`ResidualEvaluation` and `ResidualMethod`: explicit time, method,
borrowed old/older states, and event side. The native equation compiler,
native DC audit, and native RLC audit enter one `NativeMnaDevice` /
`native_mna_stamp` adapter to the same physical residual and Jacobian
kernel used by parsed models. The capacitor's previously duplicated
implicit BE/BDF2 stamp body is shared; the inductor already used the
common derivative function. The method-specific derivative arithmetic
and checked device law are retained. No new integrator, duplicated
GMRES, or per-device solver was added.

The native RLC step passes one borrowed interval/evaluation to RHS and
physical audit, using the actual immutable accepted state and plan.
The audit distinguishes initial-state constraints from the existing
BE interval energy law, refusing an unsupported method rather than
inventing a BE energy receipt. Native BDF2 history and its distinct
energy identity remain future work. Internal residual evaluation of
BDF2/Event does not make those methods public native step APIs.

The represented original CSC/RHS, normalized equation, native
ownership, resource/cancellation accounting, numerical policies and
precommit physical audit retain their actual checked semantics. No new
numeric allocation role or history copy; the existing fixed metadata
shell proof includes the new live typed views. This is a common
equation foundation for later methods, not a general nonlinear DAE
solver or unrestricted hardware/convergence guarantee.

## Actual local acceptance

Independent optimized Linux candidate gates passed:

* 28 actual residual/Jacobian seam cases (successes and explicit
  refusals), 14 singleton-projection and 10 exact-prior generic cases;
  68 native transient state records across original/projection/prior
  numerical suites, plus existing source-identity and physical audits.
* Actual resource replay: 92,715 exact pre-E markers across 232 groups
  and 188 paid cancellation cuts, with the native DC compiler/solver
  baselines and the private borrowed-evaluation check. Existing
  pre-E baselines are a refactor-specific guard, not a permanent
  compatibility restriction. Independent numerical references remain
  separate from that comparison.
* Four public native RLC integration tests and two direct shared-seam
  tests passed. The extra lossless LC example reuses the same BE plan
  over two accepted states; the seam tests exercise static R/V/I/VCCS
  and C/L Initial/BE/BDF2/Event equations, and a changing independent
  source value with unchanged Jacobian. Four parsed rational physical
  network references and actual native DC checks passed.
* Strict Clippy passed in default, no-default and feature-union
  configurations.

These are scoped local gates, not a newly qualified remote CI or
formal release. Whole-repository QA and remote results must be recorded
against their exact source separately. Public reproduction:

```sh
cargo test --release --locked --offline --test native_rlc_public_smoke
cargo test --release --locked --offline --lib native_residual_evaluation_public
```

T2a proves shared residual/linearization behavior; it does not yet
prove native BDF2 time stepping, variable-step scheduling, a
time-varying source sample API, arbitrary nonlinear/controlled-source
RLC models, a general DAE solver, large transient performance,
MATLAB/Simulink compatibility, or Windows GUI parity.

## 中文说明

T2a 是共享残差/线性化基础重构，不新增公开瞬态方法、求解器、元件、
波形、界面或兼容范围。原有物理上下文与方法成为唯一
`ResidualEvaluation` / `ResidualMethod`，明确时间、方法、借用的
一阶/二阶历史与事件侧。原生 DC/RLC 编译及审计通过一个
`NativeMnaDevice` / `native_mna_stamp` 入口复用与文本模型相同的
物理残差和雅可比内核；电容重复的 BE/BDF2 隐式印章收口，电感沿用
统一导数函数。没有新积分器或 GMRES 分支。

原生 RLC 的 RHS 与实际物理审计共享一个借用的步长/历史视图，继续
使用真实不可变状态及计划。初始化与 BE 能量审计明确区分；未支持的
能量方法拒绝，绝不把 BDF2 伪装成 BE。内部 BDF2/Event 方程可以实测，
但公开原生宿主仍仅支持初始化和固定步长 BE。没有增加数值分配角色、
复制历史数组或放宽资源门槛，更新真实元数据尺寸证明。

实际 Linux O3 独立门禁：28 个残差/雅可比成功及拒绝例、14 个单未知量
投影例、10 个精确前态例、68 条原生瞬态状态记录；232 组中 92,715 个
实际前后标记及 188 个预付取消切点完全一致，原生 DC 基线及真实借用
视图检查通过。4 个公开 RLC 与 2 个直接共享接口单测通过，含可复用
BE 计划的无损 LC、有理数文本物理网络 4 例及原生 DC 验证。默认、
无默认特性及联合特性严格 Clippy 通过。上述为本地限定证据，
不是新远端 CI 全绿或正式发布结论。

下一步才是具有真实双历史身份的原生 BDF2、独立物理/离散能量审计与
可复用变步长计划、独立源输入采样。未宣称通用 DAE、任意非线性/开关
网络、大型瞬态性能、MATLAB/Simulink 等价或 Windows GUI 验收。

Final local Linux QA: default 1,152 passed and fast broader union 1,186
passed, zero failures and 25 explicitly ignored in each. Full default
quality, actual offline WASM/Node checks and the strict three Clippy
configurations passed. The final full-quality CLI binary matched the
independently tested candidate. Remote platform validation remains separate.
