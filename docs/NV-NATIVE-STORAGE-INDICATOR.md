# Manual audited native storage indicator (T2c2b)

[English](#scope) · [简体中文](#中文说明) · [Private trial transaction](NV-NATIVE-PRIVATE-TRIAL.md)

## Scope

This stage adds a **manually selected** storage-only error indicator to the
existing native linear RLC BE/BDF2 trial. It performs the same one real
implicit solve and physical/method-specific energy audit as the prescribed
step. Only after the real audit passes does the indicator decide whether
to publish that private candidate. The ordinary prescribed step still
ignores this optional indicator. There is no automatic time selection,
retry, timestamp controller, event detection, or alternate solver.

The indicator is a bounded, calibrated leading predictor/corrector test on
represented states and represented interval words. It is not a universal
local truncation error certificate, a bound on true or global error, a
componentwise error bound, or a general DAE/algebraic-output accuracy claim.
Even a genuine mathematical zero of this indicator can coexist with
nonzero actual error. No performance comparison with MATLAB is implied.

### Actual typed host usage

The caller imports an immutable, finite binary64 tolerance array into the
same native job used by the actual bound source. In canonical source record
order, filter RLC storage devices: `[atol_0, rtol_0, atol_1, rtol_1, …]`.
Each `atol` is finite and strictly positive, in canonical volts (capacitor
terminal voltage) or amperes (inductor branch current); each `rtol` is
finite and nonnegative, dimensionless. No implicit unit conversion or
rescan at each trial. The tolerance handle is genuinely source-bound and
borrows the actual owner; storage count zero is an explicit refusal.

    let tol = job.bind_native_rlc_storage_tolerances(&source, &tolerance_pin, &cancel)?;
    let result = job.step_native_rlc_with_storage_indicator(
        &plan, history, oldest, &tol, solver_policy, &cancel);

`history` is the existing authentic previous/older pair. For BE, `oldest`
must be `None`; for BDF2 it must be the genuine predecessor of the older
state, not a recreated value vector. The actual represented previous
intervals and source/owner identities are checked before numerical work.
An older state with no predecessor/interval cannot support this indicator.
The existing BDF2 prescribed-step ratio policy is not changed and no extra
past interval-ratio bound is introduced. A finite proof that cannot be
represented is explicitly refused rather than silently changing method.

### Mathematical indicator

For each storage lane `y` (signed capacitor terminal voltage or inductor
current), let represented samples be y0 (candidate), y1 (previous), y2
(older), y3 (oldest). Let h,k,l be the genuine positive represented elapsed
intervals; ratios in the indicator refer to the mathematical quotients of
these represented words. Let Δ0=y0−y1, Δ1=y1−y2, Δ2=y2−y3.

* BE uses `e = 0.5*(Δ0 − h*f_previous)`, with the genuine previous storage
  derivative from capacitor branch current/C or inductor voltage/L.
* BDF2 uses `r=h/k`, `s=k/l`, `u=l/k`, `B=r*(1+r)/(1+u)`,
  `d=(Δ0−r*Δ1)−B*(Δ1−s*Δ2)` and
  `e=d/[1+(a0*h)*(1+k/h+l/h)]`, where a0 is the represented sealed actual
  BDF2 leading coefficient. The equal-step calibration uses **2/11**, not
  a coefficient based solely on exact-sample rather than numerical trials.
* `w = atol_i + rtol_i*max(abs(y0),abs(y1))`, and the squared normalized
  components are accumulated in source order. Let N denote the number of
  storage lanes. Outward enclosures `[L,U]` of the squared sum give
  `Accept` only if `U <= N`; `RejectThreshold` if `L > N`; otherwise
  `Uncertain`. Compare against the exact integer N, not a rounded square
  root or converted floating integer threshold.

The actual shared capacitor-history four-term proof, finite directed
interval arithmetic and typed arithmetic failure prevent silent nonzero
underflow erasure or invented certainty. Genuine unrepresentable/overflow
cases refuse. Signed-zero inputs are preserved when relevant; squared
nonnegative output bounds use canonical +0. Per-device storage lanes are
not the full algebraic state and RMS is not a maximum component error.

### Publication and resource behavior

Only the actual accepted audited indicator returns a new state and sealed
indicator receipt. Threshold rejects and uncertain bounds carry the actual
completed indicator receipt and unsealed primary-solver prefix, never a
committed candidate or output owner. Actual arithmetic or resource failure
has distinct typed evidence with completed lane count and partial paid
prefix. Cancellation at the second trial barrier takes precedence, but
retains actual completed or partial indicator evidence. All already paid
work is retained; rollback drops actual candidate and scratch. A later
explicit caller retry uses authentic unchanged history and plan.

The implementation uses one streamed pass in canonical source order, fixed
scalar raw lane records and no extra numerical owner or proportional lane
buffer. Extra genuine history/tolerance read-only owners are counted by
actual distinct capacity. Logical work is deterministically preauthorized
with the existing bounded WorkPrepay ceiling: tolerance pair cost 8; header
BE 32/BDF2 3072; each device 16; each actual storage lane BE 2048/BDF2
3072; final exact integer comparison 32. Thus indicator W=header+16*d+
lane*N+32, with 2+d+N actual paid actions on success. These are conservative
logical budget units, not CPU cycles, fixed physical memory or timing
predictions. Partial failures retain actual paid prefixes, and completed
validation/indicator work has no speculative tail. The existing true
cleanup, commit and finite-resource accounting remain in effect.

## Independent verification (Linux x86_64)

Independent optimized (O3) tests exercise the actual one-trial path over
279 synthetic manual profiles derived from 12 genuine chronological
prescribed-source sequences: 208 actual `Accept`, 71 actual
`RejectThreshold`, and 12 separate missing-oldest refusals. Independent
expected lane raw words, component and running-sum bounds are compared
against real candidate/history observations. Additional 23 arithmetic
helper cases and five exact integer comparisons cover uncertainty,
signed zero, subnormals, strict threshold and explicit arithmetic refusal.
All five actual resource/metadata groups passed, including real cancellation,
competing job debit, owner/pin capacity and rollback, and 129 storage-lane
paid actions. The compiled logical metadata bounds were
`[5712,2576,6032,5528,8176]` bytes, not measured RSS or physical stack size.
The previous 117-state/105-plan external numerical score was exactly
unchanged.

Reproduce the compact repository test (genuine unit RC, manual BE accept,
BDF2 threshold rejection and safe explicit retry):

    cargo test --locked --offline --lib manual_storage_indicator_accepts_be_and_rejects_then_retries_bdf2

The full Linux local gate passed 1,159 default tests / 0 failures / 25
ignored, strict Clippy, 49/49 acceptance and actual offline WASM/Node
bitwise axis/reshape/FFT checks, network zero. The portable source roster
includes the new indicator module. The preceding T2c2a Windows standard job
was cancelled during a cold release compile at its 20-minute job deadline,
not an observed assertion failure. The previous opt-in CI completed successfully. The standard Windows GNU job allowance
is increased to 40 minutes without dropping quality commands. New push
CI subsequently completed successfully in both standard and opt-in Windows/Linux workflows.

## 中文说明

本阶段是在统一 BE/BDF2 原生试步事务内加入**调用者手动选择**的储能误差指示器，而不是自动步长控制器。真实线性 RLC 隐式求解、原始方程与严格物理/能量审计仍先执行一次；审计通过才执行指标判断。普通指定步长入口不受此选项影响，不新建求解器、不自动重试或降级。

容差由同一原生 job 的真实不可变 F64 数组绑定到实际物理源。按源记录顺序筛选电容/电感，每个储能量一对 `[绝对容差, 相对容差]`；绝对容差严格为正，电容用 V、电感用 A，相对容差无量纲且非负，不做隐式单位换算。无储能或历史缺失显式拒绝。BE 不接受第三历史；BDF2 要求真实 older 的前驱及原始时间步字，不允许通过复制数值伪造历史。

对实际代表值构造校准的预测-修正指示器：BE 用 `0.5*(Δ0−h*f_previous)`；BDF2 使用真实 h/k/l 数学比率、实际已封印的 a0，`e=d/[1+(a0*h)*(1+k/h+l/h)]`，等步长前导校准为2/11。每个储能量按其自身量纲容差归一化，累计平方和的外包区间 `[L,U]`；仅 `U≤N` 接受，`L>N` 拒绝，重叠则明确不确定并不提交。N 是精确整数，不使用舍入后的均方根阈值。无法保证有限算术区间、非零擦除等情形不得默默放行。该指示器不是普适真实局部/全局误差证明，不代表代数量时间精度或逐分量误差保证；真实零指标也可能存在非零实际误差。

拒绝和不确定返回真实已完成的指标审计及未封账主求解工作证据；算术/资源错误返回真实部分证据。判断后的实际取消屏障优先，但保留当时的完整/部分指标工作证据。拒绝实际释放未提交角色，不分配成功输出 owner、不修改已接受历史、已付工作不退款。逐储能量流式扫描，不创建额外数值数组；以真实额外历史/容差所有权计量。指标逻辑工量为 `header+16*d+lane*N+32`，BE header32/lane2048、BDF2 header3072/lane3072，容差配对8；这不是 CPU 周期、内存或耗时预测。后续时间戳/自动重试/步长控制必须独立设计验证。

优化 O3 真正验证279组手动试步（208接受、71阈值拒绝）、12个缺真实最老历史的拒绝控制、23项实际算术与5项精确整数比较，5组真实资源/元数据验证。旧117状态/105计划外部评分保持逐项一致。角色计量 `[5712,2576,6032,5528,8176]` 字节是逻辑容量，不是进程 RSS 或物理栈实测。公开单 RC 回归可用上面 cargo test 命令复跑。Linux 默认1159/0/25、扩展1193/0/25、49/49验收、严格默认/扩展/无默认 Clippy、实际离线 WASM/Node 全通过。新增 Rust 模块已计入 Windows 便携清单。上一阶段 Windows 标准质量作业在冷编译中达到20分钟预算被取消，未观察到测试断言失败，上一阶段扩展 CI 全成功；本阶段 Windows GNU 标准质量预算调整40分钟，验收不删除。T2c2b 新提交远端 Windows/Linux 标准与扩展 CI 均通过。
