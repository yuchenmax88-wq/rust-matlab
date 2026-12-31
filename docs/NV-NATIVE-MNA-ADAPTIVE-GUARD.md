# Native adaptive state guard (N4a)

[English](#interface) · [简体中文](#中文说明) ·
[Shared adaptive trial](NV-NATIVE-MNA-ADAPTIVE-BE-TRIAL.md) ·
[Rolling controller](NV-NATIVE-MNA-ADAPTIVE-BE-CONTROLLER.md) ·
[Drive-knot alignment](NV-NATIVE-MNA-ADAPTIVE-KNOT.md)

A native MNA trajectory can stop on the first observed directional threshold
crossing of one authenticated voltage or current coordinate. The new direct
Rust guarded controller shares the existing adaptive BE controller, actual
step-doubling trials, strict physical audit, drive-knot cap and true state
ownership. A guard is not a separate simulation engine or an interpolated
event detector. Its crossing evidence consists of two actual adjacent
**discrete provisional samples**; it does not certify a continuous zero,
perform event resets or change a circuit's topology.

## Interface

The public API is in `ruat::resource_context_v1::ledger_v1`. Use
`quote_native_mna_adaptive_be_guarded_controller_context_v1` and
`create_native_mna_adaptive_be_guarded_controller_context_v1` for a
dedicated context quote and actual guarded controller permit. The permit
provides `adaptive_mut()` and `drive_pwl()` as borrowed genuine lower
authorities, e.g. to create the actual Initial state. There is no mutable
conversion to the unguarded controller. The same resource limits and ledger
slot model apply; a dedicated bounded metadata quote accounts for the
additional genuine guard and failure evidence.

A `NativeMnaAdaptiveBeGuardV1` specifies one zero-based state coordinate,
physical unit, direction and finite represented threshold. Node voltages
occupy the first `source.nodes` coordinates, followed by native branch
currents. The declared guard unit must match the coordinate class.

```rust
use ruat::resource_context_v1::ledger_v1::{
    NativeMnaAdaptiveBeGuardDirectionV1,
    NativeMnaAdaptiveBeGuardV1,
    NativeMnaAdaptiveBeUnitV1,
};

let guard = NativeMnaAdaptiveBeGuardV1 {
    index: 0,
    unit: NativeMnaAdaptiveBeUnitV1::Voltage,
    direction: NativeMnaAdaptiveBeGuardDirectionV1::Rising,
    threshold: 2.0,
};
```

With the real job, guarded permit, bound structure and drive program,
authentic previous state and existing
`NativeMnaAdaptiveBeControllerPolicyV1`, call
`JobBudgetV1::begin_native_mna_adaptive_be_guarded_controller_v1`.
Authentication is the existing same-context/job/structure/program check.
Guard validation is a genuine separately authorized operation before the
ordinary Start validation. If either fails, the original authentic state
token is returned with a typed error and actual meter evidence. The
successful `NativeMnaAdaptiveBeGuardedBeginReceiptV1` holds both real
validation and Start work receipts.

The opaque `NativeMnaAdaptiveBeGuardedControllerV1` owns the real current
and optional adjacent predecessor. It exposes read-only `current()`,
`older()`, `status()`, `counters()`, `next_h()`, `guard()` and
consuming `into_states()` to recover the genuine pair. The configured guard
cannot be silently replaced while running. One call to
`JobBudgetV1::advance_native_mna_adaptive_be_guarded_controller_v1`
has the ordinary controller's one-trial discipline, returning
`NativeMnaAdaptiveBeGuardedAdvanceReceiptV1` or a typed
`NativeMnaAdaptiveBeGuardedControllerErrorV1`. Both include the actual
ordinary controller evidence and a separate bounded guard receipt. A complete
embeddable example including model binding, Initial, policy and the retained
token checks is in the [actual public test](../tests/native_adaptive_guard_public_v.rs).

## What a crossing means

Only after the actual N3a coarse/fine indicator has accepted a private
midpoint/final pair, the guard reads the real current, midpoint, then fine
state at its one selected coordinate. The same authenticated source,
structure/program, actual pin owner, lineage, predecessor/time/step and
actual candidate summary relation are checked. The coarse trial result is
not a candidate guard sample. Every sampled value is finite and its native
binary64 bit pattern is retained; signed zeros compare numerically equal.

Adjacent samples are evaluated chronologically:

| Direction | First qualifying adjacent pair |
| --- | --- |
| Rising | left value < threshold and right value ≥ threshold |
| Falling | left value > threshold and right value ≤ threshold |

A right endpoint exactly equal to the threshold therefore qualifies only
when its left endpoint was strictly on the required side. A starting
endpoint already equal to the threshold does not retrigger. Nothing is
computed by subtracting the threshold from the values or interpolating
between them. This avoids subtraction overflow and preserves the actual
sample bits. If the current→midpoint pair crosses, the engine stops reading
guard coordinates after the midpoint. Otherwise it checks midpoint→fine.
The first observed crossing is retained, including an interior crossing
that cannot be identified from the two macro endpoints alone.

The guard receipt contains at most three genuine samples. Each has actual
lineage, predecessor lineage, step index, raw time/value bits, numerical x
owner ID and sealed work evidence. The optional crossing identifies the
left/right sample indexes. It is not an independent numerical owner, a new
root approximation or a promise that there was no earlier unsampled
crossing. Neither endpoint of a provisional pair is promoted just because
a crossing was observed.

- **Clear:** the ordinary genuine Decision commits the actual adjacent
  midpoint/final states and retires the previous pair, exactly as before.
- **Crossing:** the same actual Decision authorizes terminal
  `Stopped(GuardCrossing)`, preserving both previous state tokens,
  next step and last rejection history. The genuine N3a trial was issued
  and completed, but neither controller accepted nor rejected count is
  incremented. The private candidate tokens are dropped. No accepted
  event state or post-crossing trajectory is invented.
- **Estimator rejection, no-trial stop or lower failure:** no guard scalar
  acquisition or charge. The genuine ordinary result or error remains.
- **Already terminal:** authenticating and advancing again is a no-op with
  real terminal status and no new guard work/evidence.

The original state and genuine private pair receipts, with consumed
lineages and irrevocably paid work, make rollback explicit. The returned
guarded cursor may be consumed to recover its original current and optional
older state. A caller may then explicitly begin a new constrained trial
from the genuine current token with a different initial/max step, not with
an interpolated or copied accepted state. Automatic state-event localization
and event-reset consistency are separate work; a smaller real BE grid can
change represented state values and must be checked again.

## Concrete discrete reference cases

The public fixture uses genuine native V/R/L equations, R=L=1, initial
node voltage 1 V and inductor current 1 A. For the driven first pulse
segment V(t)=1+8t, a real macro target 0.5 s has the following independent
exact discrete references (actual values are independently scored against
these references, not passed as future guesses):

| Time (s) | Node voltage (V) | Inductor current (A) |
| ---: | ---: | ---: |
| 0 | 1 | 1 |
| 0.25 | 3 | 1.75 |
| 0.5 | 5 | 3 |

A rising voltage guard of 2 V selects samples 0→1 (only two reads);
a 4 V guard selects samples 1→2 (all three reads). A 6 V threshold
does not cross; the actual pair can commit. A rising inductor current
threshold of 2 A selects samples 1→2 using its authentic branch coordinate.
After a 2 V crossing, an explicitly reissued shorter true trial from the
same prior to 0.25 s has its midpoint at 0.125 s with voltage exactly 2 V.
This is a different solved discrete bracket, not an inferred event time.

The independent cases also include falling from an actual previously
accepted state, exact represented midpoint equality, wrong-direction
clear, an interior-only current crossing where macro endpoint currents
are both −4.5 A and the actual midpoint is −4.75 A, signed-zero initial
equality, an actual estimator rejection, typed lower physical refusal,
and an actual no-trial minimum-knot stop. The separate connected
100,000-node equilibrium case uses one selected branch coordinate and
real lower trials over the whole native system; it is a bounded verification
case, not a claim of arbitrary nonlinear event scalability.

## Work, cancellation and safety boundary

The ordinary controller's paid Start128, next-knot lookup, Plan64,
eligible Grid32 checks, actual N3a three-step work and Decision64 remain.
Added work only on the guarded lane:

| Phase | Actual work | Published evidence |
| --- | ---: | --- |
| GuardValidate | 64 | Successful finite threshold, unit and coordinate validation; no numerical scalar read. |
| GuardRead | 32 per actual sample | One genuine paid sample, with previous sealed sample comparison; stops at earliest crossing. |
| Decision | Existing 64 | Ordinary pair commitment or distinct GuardCrossing terminal, not an extra solve. |

Each actual read is preceded by its own authorization and cancellation
barrier. Its receipt and any crossing become completed evidence only after
the actual seal and post-seal cancellation check. Invalid coordinate/unit/
threshold is a typed GuardValidate error. A one-short budget or cancellation
during a guard read leaves its actual active work and previously sealed
sample prefix, retaining the original cursor and releasing the private pair.
A subsequent Decision failure preserves genuine guard evidence but reports
DecisionFailure, not a committed crossing. The resource tests compare real
manual lower receipts, exact metered work and owner/pin cleanup; no numerical
tolerance or physical check was relaxed.

The ordinary unguarded API has no added guard fields or guard cost, and its
fixed/unguarded adaptive wire path remains the same. Guarded output is not
yet exposed in the N3e file CLI or schema4 writer. Multi-guard priorities,
simultaneous crossings, automatic localization, persistent reset maps and
right-continuous topology events require further native architecture/test
work. This milestone does not assert complete MATLAB/Simulink compatibility.

## Reproduce independent checks

The [frozen Fraction oracle and references](../validation/native-adaptive-guard/README.md)
and the genuine resource tests are part of the repository. Build/run offline:

```sh
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_adaptive_guard_public_v
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_mna_adaptive_be_guard_resource_public
cargo test --release --locked --offline --features runtime-scalable-value-experimental \
  --test native_adaptive_guard_public_v guard_100k_actual_connected -- --ignored
```

## 中文说明

N4a 在同一套原生 MNA 自适应后向欧拉求解器的真实试算提交边界增加一个物理
状态守卫。用户可指定一个实际节点电压或支路电流坐标、有限阈值以及上升/
下降方向。坐标及单位须与真实认证的结构和状态匹配；不增加第二套求解器、
不放宽原有物理审计或误差判断。

只有真实全步/半步估计接受后才按当前态→中间态→终态顺序读取守卫坐标。
上升跨越定义为左值严格低于阈值且右值大于或等于阈值；下降反之。起点刚好
等于阈值不会重复触发。首次跨越即停止读取，记录真实时间、值的原始
binary64 位、状态所有者、相邻谱系及实际资源凭证。若未跨越，原有提交机制照常
提交真实相邻状态；若跨越，原有真实 Decision 检查通过后进入
`Stopped(GuardCrossing)`，保留原当前及相邻历史，不将试算状态伪造为
事件后的已接受状态。已真实开始和完成的试算计数、已付资源不会退款或隐藏。

例如上文 V/R/L 脉冲在 0、0.25、0.5 秒的节点电压为 1、3、5 V。
上升阈值 2 V 只需前两次真实读取；4 V 在第二个区间跨越；6 V 则不跨越。
原当前态保留时，调用者可以显式创建目标 0.25 秒的真实更短试算，其实际
中间态 0.125 秒电压为 2 V。这不是插值计算的连续事件时刻。独立验证还包括
宏步端点电流相同、仅内部中间态跨越的案例，真实拒绝及物理失败、无试算终止、
符号零、真实资源不足及取消后的所有权清理。

守卫配置为真实授权64 credits，实际每次坐标读取32 credits，原有
Decision64 不变；估计拒绝、物理失败、无试算及终止重复调用不产生守卫读取
费用。类型化失败保留实际已密封读取前缀；若已检测跨越但 Decision 失败，
明确报告 DecisionFailure，不冒充已提交事件。

当前提供独立 Rust 宿主入口；N3e 文件 CLI 与 schema4 输出未加入守卫接口。
本阶段证明的是实际离散相邻样本的方向性跨越与状态回滚，不认证连续时间根、
自动事件定位、状态重置或多守卫优先级。后续应在同一原生内核逐步扩展这些能力。

## Actual local verification

Final Linux optimized CLI SHA-256
`16e1a0c154f4822eada3a72ae8bbd2e8e4f84d0a36a475b8b1b0924db8d0f1d0`.
Twelve independent numerical groups, five public resource groups and two
private paid cancellation groups passed in standard Debug and optimized
builds. All nineteen ordinary targeted tests passed directly in optimized
test binaries with 1 MiB stacks, without increasing the standard Debug
test stack. The separate actual connected 100,000-node, 200,000-coordinate
equilibrium test passed both profiles; one chosen branch guard read three
real scalar samples and total actual ledger work was 1,377,214,170 in each
profile. This is not a general performance or MATLAB comparison.

The independently derived interior-only current case has actual source
current −4.5, −4.75, −4.5 A, with threshold −4.625 A. Real falling crossing
occurs on the first segment and rising on the second, despite equal macro
endpoints. Real estimator rejection, original strict lower StorageLaw
failure, no-trial and terminal-repeat paths authorize no guard reads.
Exact one-short and cancellation boundaries preserve actual completed
work and retained prior pair. Explicit metadata phase max avoids duplicate
context charges between sequential meter, cold mapping and cleanup.

All 80 historical fixed-wire lanes and all 82 actual unguarded adaptive
CLI cases (including both connected 100,000-node input carriers) preserved
stdout/stderr/status and actual resource fields byte-for-byte. The separate
80-case digest replay also passed. Final default **1,357** and expanded
**1,395** Rust tests passed, zero failures, 49 explicitly ignored (the new
scale case was run separately), alongside 49 acceptance checks, strict
format/default/no-default/expanded Clippy, offline WASM build and six Node
checks, CLI and historical fixed-output gates. The new actual guarded
public/private and scale gates are included in Linux CI. No claim of
continuous root localization, event-state reset or guarded CLI compatibility.
