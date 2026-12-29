# Native single-advance adaptive passive RLC controller (T2c2c2)

This increment builds on the real audited native trial, the bounded storage
indicator and the disjoint prepayment receipts. It **does not** implement a
second integrator, a replacement physical model, or automatic fallback.
It exposes one explicit, cancellable call per attempted interval. The caller
chooses when to advance again and may stop without accumulating a trajectory
in the controller. This is a passive linear RLC scope, not a general DAE
solver, automatic global error guarantee or MATLAB performance claim.

## Shared API and ownership

Use `quote_native_rlc_adaptive_context_v1(request, slots)` to obtain the
actual dedicated metadata shell and the existing host-admission quote.
`create_native_rlc_adaptive_context_v1` returns the same resource context
implementation and one private-field, non-cloneable permit tied to that
actual context. Ordinary contexts keep their existing shell. The controller
reserves its dedicated metadata role for the context's lifetime, not as an
assertion of physical RSS. Other contexts can be quoted independently.

Within a real job, bind the authenticated source, genuine Initial state,
source-bound storage tolerance carrier, the one permit and explicit
`NativeRlcAdaptivePolicyV1`. Failed binding returns the original permit
and Initial state along with typed error and actual paid prefix. Successful
binding charges 256, stores actual start time, and latches Completed when the
start and stop times are numerically equal (including signed zero). No solve
occurs. The controller holds at most the latest three accepted state owners
and their represented timestamp words; extraction moves the latest owner and
releases the other owners and permit. No numeric output clone is created.

## One attempted advance

* The job/context/cancellation authority is checked before sticky status or
  limits. A Completed/Terminal result or exhausted explicit accepted/per-step/
  total attempt count performs no new paid scheduling or trial.
* An active call preflights 896 and pays 256 for authenticated ring validation,
  512 for bounded time/proposal selection and 128 for the precomputed stamp.
  One actual seal follows. Cancellation before the seal does not issue an
  attempt. Once sealed, the call issues exactly one actual plan and at most
  one existing audited indicator trial. The full schedule is 896 paid, three
  actions, one refill and two real barriers.
* First two accepted intervals use existing backward Euler; subsequent
  accepted-history trials use the existing history-authenticated BDF2 kernel.
  No numerical downgrade on refusal. Positive exact represented intervals
  obey the caller bounds and, after an accepted interval, the exact ratio
  [1/2, 3/2] in addition to the kernel's original represented seal.
* Based on actual accepted squared-error upper bound U and storage count N,
  the next factor is 1.5 when 16U≤N, 1.25 when 4U≤N, otherwise 1. A completed
  threshold or uncertainty rejection uses factor 0.75. One rounded product
  is clamped to exact representable allowed bounds; retry must be strictly
  smaller both as requested and as an actual represented interval. Timestamp
  advancement stores the actual stop word on a clamped/equal endpoint and
  requires exact represented subtraction, not a timestamp extrapolation.
  Exact lower-bound infeasibility is distinguished from a failed deterministic
  proposal; no alternative interpolation or hidden retry is performed.
* Acceptance rotates the genuine ring and updates prechecked counters without
  a fallible postcommit admission. Completed threshold and uncertain trials
  retain the accepted owners/time, increment rejected attempts and sum only
  real disjoint prepaid work: schedule, coefficient/compile/rank/plan CSC,
  trial CSC pair/RHS/primary GMRES, Stage A performed probes, Stage B auxiliary,
  physics audit and indicator. Partial errors retain actual typed evidence,
  never an invented aggregate. Other concurrent jobs do not enter the sum.

Resource numbers here are logical paid work and bounded metadata roles, not
wall time or physical memory consumption. Resource admission uses the existing
explicit/device-informed policy; no ordinary shell expansion, numeric owner
caps, solver tolerances or physical energy gates are silently changed.

## Reproduction and scope

    cargo test --locked --offline --lib represented_stop_word_preserved_at_signed_zero_crossing
    cargo test --locked --offline --test native_rlc_public_smoke public_adaptive_rc_single_advance_rejection_and_retry

The public RC example completes a real rejected step and genuine smaller
accepted steps on the same controller and checks ownership, explicit paid
work and an independent scalar analytic recurrence. The endpoint regression
checks actual negative-zero stop representation. Separate independent V
and R verification cases use genuine contexts/owners and actual manual
trial replay, not mock state tokens or a second production evaluator.

## Independent optimized local verification (Linux x86_64)

Actual O3 binary verification passed four V gates plus an actual metadata
observation, seven R gates, and the signed-zero endpoint regression. The
external independent analytic scorer accepted 29 scenarios (16 varying-step
shadow trajectories, 12 fixed-grid convergence checks, one genuine uncertain
trial). The same native plan/indicator raw words are compared against a
separate real manual context. The fixed-grid RC/RL/RLC results confirm the
expected second-order trend within the tested family; this is not a general
LTE guarantee. Pure proposal controls separately test represented time,
bounds, ratio, and deterministic refusal.

Actual resource test cases exercise dedicated metadata cap/host headroom
one-short and exact admission, original owner/permit on failed bind,
four-step zero-equilibrium ring with retirement and extraction, complete
threshold/uncertainty evidence, actual isolated versus competing job
prepayments, schedule and downstream cancellation cuts, and allocator
extra-capacity exact/one-short controls. The genuine pre-existing BE
coefficient hook is *after* its 8-credit payment; cancellation there therefore
retains 896 + 8 rather than falsely treating it as a plan Entry cancellation.
The original frozen fixture and its narrowly corrected supplement are kept
separately.

Compiled actual dedicated logical role maxima were
`[8192,3648,3232,9512,8704,12584,11392,9664,9144,9192,3992]` bytes;
the dedicated shell is 12,584 bytes and the ordinary unchanged manual roles
were `[5712,2576,6048,5544,8056]` beneath 8192. No general physical RSS claim.
The old actual private trial, manual indicator, disjoint accounting, Stage
A/B and nonuniform coefficient cancellation/proof gates also passed in O3.
The separate actual optimized public test suite passed 9/9, and all 3
retained-variable independent groups passed. All 117 states / 105 plans
and raw prior observations remained byte-identical to the immediately
preceding independently verified source. Full default product quality passed
1,161 tests, zero failures and 25 explicitly ignored; 49/49 acceptance,
strict default Clippy and actual offline WASM/Node (9 axis and 4 reshape
bitwise variables, FFT 17 cases/8,074 bitwise components, zero network).
Expanded product quality (native GEMM, LU condition and Linux observation)
passed 1,195 tests, zero failures, 25 explicitly ignored; strict expanded
and no-default Clippy also passed. Remote CI for this increment is pending
at publication.

## 中文说明

T2c2c2 在同一个真实原生隐式求解/物理审计/储能指标内核上增加单次推进控制器。专用上下文直接沿用资源准入逻辑，实际按编译类型的并存角色计价，单一不可复制许可绑定真实上下文；普通 8192 逻辑元数据壳不提高。绑定失败归还原始许可与真实 Initial，不复制数值；成功支付256，固定三态环仅保留真实接受历史。提取最新状态释放旧历史，无轨迹数组、无内部多次试算。

活动推进先真实校验，再按 256/512/128 支付调度共896并封账；一次真实计划、最多一次已有审计指标试步。前两次接受为 BE，之后 BDF2；实际步长遵循用户范围、精确表示比例 [0.5,1.5] 以及原内核认证。接受因子按误差上界 16U≤N/4U≤N 为1.5/1.25/1，拒绝与不确定用0.75，真实下一步长必须严格变小才重试，精确端点保留设定原始位。无自动降级、隐藏重试或把数值不足当作完成。

真实接受移动状态环与预检计数；真实完成的阈值拒绝/不确定完整保留接受历史并精确累计14类分项实际预付，取消或部分失败保留真实证据，不混入其他 job 工作。不承诺通用 DAE、全局误差、任意非线性电路、GUI、MATLAB 同机性能或正式发行。源码例子与独立验证分开，使用上列命令复跑。

独立 Linux O3 V4组/29场景、R7组、有符号零、公开9项及旧独立3组均通过；117状态/105计划旧实际原始记录逐字节一致。实测专用逻辑角色 `[8192,3648,3232,9512,8704,12584,11392,9664,9144,9192,3992]`，专用12584、普通8192不提高。完整本地默认1161/0/25、扩展1195/0/25、49/49验收、三配置严格 Clippy 及真实离线 WASM/Node 通过。本次仍为源码里程碑，远端 CI 待核验。
