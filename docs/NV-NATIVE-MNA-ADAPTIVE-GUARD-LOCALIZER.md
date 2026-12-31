# Native adaptive discrete guard localizer (N4b)

[English](#interface) · [简体中文](#中文说明) ·
[Native state guard](NV-NATIVE-MNA-ADAPTIVE-GUARD.md) ·
[Shared adaptive trial](NV-NATIVE-MNA-ADAPTIVE-BE-TRIAL.md) ·
[Rolling controller](NV-NATIVE-MNA-ADAPTIVE-BE-CONTROLLER.md) ·
[Drive-knot alignment](NV-NATIVE-MNA-ADAPTIVE-KNOT.md)

A dedicated native Rust localizer can search a bounded discrete crossing
interval by issuing fresh shorter adaptive backward-Euler trials from an
authentic retained accepted state. It uses the same underlying MNA/DAE
equations, controller, physical audit, private step-doubling pair and guard
as N4a. Each public advance attempts **at most one** actual lower trial.
A localized bracket consists of two genuine adjacent sampled states from
one actual accepted trial, even when the controller does not commit that
pair. It is not a continuous-time zero or a post-event state.

Importantly, a crossing found on a coarse discrete trajectory can disappear
when the system is solved again on finer steps. The earlier bracket is
retained as historical evidence and a time ceiling, **not** as a sign on
the new trajectory. A disappearing crossing is not manufactured into a
root or a global assertion of event-freedom.

## Interface

Use the public namespace `ruat::resource_context_v1::ledger_v1`:

- `quote_native_mna_adaptive_be_guard_localizer_context_v1(request, slots)`
  returns a dedicated bounded resource quote; the corresponding
  `create_native_mna_adaptive_be_guard_localizer_context_v1(request, slots, cancel)`
  creates the real context and opaque `NativeMnaAdaptiveBeGuardLocalizerPermitV1`.
  The permit borrows the genuine lower authorities through
  `adaptive_mut()` and `drive_pwl()`; it cannot be converted to a mutable
  ordinary/guarded controller.
- `NativeMnaAdaptiveBeGuardLocalizerPolicyV1` adds a finite, strictly
  positive represented `time_tolerance` in the time coordinate and an
  explicit `max_localization_attempts`. This is separate from the existing
  ordinary controller policy's minimum/initial/maximum step sizes, authored
  end, total attempts and consecutive rejection limits.
- `NativeMnaAdaptiveBeGuardV1` still configures one actual node voltage
  or branch current coordinate, directional predicate and finite threshold.

For example, with an already-created localizer permit, actual structure,
drive program, authentic Initial state and ordinary adaptive policy:

```rust
use ruat::resource_context_v1::ledger_v1::{
    NativeMnaAdaptiveBeGuardDirectionV1,
    NativeMnaAdaptiveBeGuardLocalizerPolicyV1,
    NativeMnaAdaptiveBeGuardV1,
    NativeMnaAdaptiveBeUnitV1,
};

let guard = NativeMnaAdaptiveBeGuardV1 {
    index: 0,
    unit: NativeMnaAdaptiveBeUnitV1::Voltage,
    direction: NativeMnaAdaptiveBeGuardDirectionV1::Rising,
    threshold: 2.0,
};
let localization_policy = NativeMnaAdaptiveBeGuardLocalizerPolicyV1 {
    time_tolerance: 1.0 / 32.0,
    max_localization_attempts: 4,
};
let (mut cursor, begun) = job.begin_native_mna_adaptive_be_guard_localizer_v1(
    &mut permit, &structure, &program, initial, adaptive_policy,
    guard, localization_policy, &cancel,
)?;
let round = job.advance_native_mna_adaptive_be_guard_localizer_v1(
    &mut permit, &structure, &program, &mut cursor, &cancel,
)?;
```

The full [public numerical test](../tests/native_adaptive_guard_localizer_public_v.rs)
shows actual resource binding, Initial acceptance, all subsequent advances
and independent exact-reference checks. The schematic call above assumes
an error-handling context that preserves the original state token returned
on an unsuccessful begin.

The opaque `NativeMnaAdaptiveBeGuardLocalizerV1` exposes:

- `current()`, `older()`, `counters()`, `next_h()`, `guard()`, and the
  dedicated `status()`;
- `localization_attempts()`, derived from the actual base issued counter
  minus the first genuinely committed crossing's issued counter (zero
  before a crossing);
- `last_bracket()`, `ceiling_time_bits()`, `pending_mid_cap_bits()`, and
  consuming `into_states()`, which returns the actual accepted current and
  optional adjacent predecessor, not a synthetic event state.

`NativeMnaAdaptiveBeGuardLocalizerBeginReceiptV1` records actual
localizer validation and genuine guarded begin receipts.
`NativeMnaAdaptiveBeGuardLocalizerAdvanceReceiptV1` carries the genuine
guarded controller receipt and separate `localization` progress.
`NativeMnaAdaptiveBeGuardLocalizerErrorV1` similarly retains the underlying
typed guarded/base error, real active work and actual progress. The progress
contains successful plan and decision receipts (where present), actual
persistent status, derived attempts and current ceiling/cap. The separate
decision evidence can contain a merely **proposed** bracket/status when the
later genuine base Decision fails; that proposal is not persistent state.

## Search, commitment and terminal meanings

After the first actual observed directional crossing, the previous accepted
pair remains held by exactly the same base cursor. The historical right
sample sets the ceiling of the search. If a bracket is wider than the
requested tolerance, the next strict search cap is the actual crossing
trial's midpoint: even a second-half crossing must retry with a genuinely
smaller target. This does not interpolate a root or promote an old midpoint.

The paid localization plan authenticates this retained history and authorizes
rearming the internally stopped base controller only when the actual
pending cap is valid. It cannot reset the base issued/rejected counters,
replace history, or permit a target beyond the historical ceiling. Within
the original Plan64, the existing authored next knot, end and extra local
cap constrain the real target; a numeric tie selects the actual authored
knot word. There is no waiver of the existing minimum step, maximum step,
strict rejected-step shrinkage or representable equal-half grid checks.

The original actual trial and N4a guard produce at most three authentic
sample receipts with lineage, predecessor, step, raw time/value bits,
owner ID and work evidence. Rising and falling predicates retain the same
strict-left/inclusive-right semantics. The localizer's bracket contains the
two actual qualifying samples, their outward-rounded positive finite
width upper bound, and the actual trial midpoint and target bits. No
uncertified interpolation, extra scalar read, or altered lower solve
contributes to that bracket.

On a real accepted trial:

- A crossing can produce a localized bracket when its actual outward width
  is no larger than the requested tolerance. Otherwise it may prepare a
  further genuine midpoint-capped retry, subject to both attempt budgets.
  In both situations the original genuine Decision still stops on
  `GuardCrossing`, retaining the pre-crossing pair and dropping the private
  candidate owners.
- If a new accepted trial is clear, only that actual midpoint/fine pair can
  commit. The historical bracket does not prove a crossing on these
  new states. The first successful clear commit consumes the pending
  midpoint cap; continued actual progression is still bounded by the
  historical ceiling. Actual arrival there without another sampled
  crossing yields `RefinedIntervalClear`.
- An actual estimator rejection uses the ordinary rejection/shrink rule,
  does not sample a guard, and creates no localizer Decision. It counts as
  an issued trial during refinement. Lower failure likewise retains its
  actual typed error and issued count without a fabricated localization
  result.

Localizer status is distinct from the genuine base status:

| Localizer status | Meaning |
| --- | --- |
| `Ready` | Further real work is allowed. After a genuine crossing the base may be `Stopped(GuardCrossing)` awaiting an authenticated paid local plan. |
| `Finished` | The ordinary trajectory finished without an active crossing window. |
| `Localized` | A genuine discrete adjacent-sample bracket meets the outward width tolerance; the private candidate pair is not committed. |
| `RefinedIntervalClear` | Newly solved, accepted progression reached the historical ceiling with no further sampled crossing. This is not continuous/global event-freedom. |
| `Stopped(code)` | A real policy limit, representability issue, or typed failure terminated the localizer without a fabricated localized result. |

The localization budget counts actual further issued trials after the first
genuine crossing, not calls, meter phases or plan-only stops. Zero permits
a first crossing to be classified but no further refinement of a too-wide
bracket. Reaching the last allowed issued trial does not negate an actual
qualifying localized bracket or actual accepted clear-at-ceiling result.
If a last permitted clear pair only partially covers the historical window,
the genuine pair still commits, with an explicit unresolved limit
termination. It is not rolled back artificially. A terminal repeat only
authenticates existing authority and returns the actual localizer status and
base snapshot, with no new trial, guard, plan, decision or meter work.

## Independent discrete reference cases

The synthetic fixture is the same real native V/R/L circuit with R=L=1,
authentic Initial `[1,-2,1]` (node voltage, source current, inductor
current), and an authored rising voltage segment V(t)=1+8t for
0≤t≤0.5 s. All future states come from actual lower solves. The
[Fraction oracle](../validation/native-adaptive-guard-localizer/reference.json)
is a separate exact discrete reference, never imported as future state.

### True bracket localization, width 1/32 s

Choose a rising node-voltage guard at 2 V, requested width 1/32 s
and an adequate ordinary minimum step (e.g. 1/64 s in the fixture).
The actual controller can perform this sequence:

| Actual trial start → target (s) | Genuine sampled V values (V) | Actual qualifying bracket (s) | Genuine current after advance (s) |
| --- | --- | --- | ---: |
| 0 → 1/2 | 1, 3 (first crossing, fine guard read skipped) | [0, 1/4] | 0 |
| 0 → 1/4 | 1, 2 (first crossing, fine guard read skipped) | [0, 1/8] | 0 |
| 0 → 1/8 | 1, 3/2, 2 | [1/16, 1/8] | 0 |
| 0 → 1/16 | 1, 5/4, 3/2 | none, actual pair commits | 1/16 |
| 1/16 → 1/8 | 3/2, 7/4, 2 | [3/32, 1/8] | 1/16 |

The last actual sampled bracket has width 1/32 s and qualifies as
`Localized` after four further issued attempts. The accepted current is
still 1/16 s, with actual value 1.5 V and its genuine adjacent
predecessor at 1/32 s. In particular, even though the last right sample
equals 2 V, neither bracket endpoint is claimed to be an accepted event
state or an exactly localized continuous root.

### A crossing can disappear on the refined discrete trajectory

Choose a rising **inductor current** guard at 23/8 A (2.875 A).
The first coarse macro and the refinement use the real same circuit and
actual different lower grids:

| Actual trial start → target (s) | Genuine sampled I_L (A) | Result |
| --- | --- | --- |
| 0 → 1/2 | 1, 7/4, 3 | Actual bracket [1/4, 1/2], prior current held |
| 0 → 1/4 | 1, 5/4, 13/8 | Clear; commit actual 1/4 s pair |
| 1/4 → 1/2 | 13/8, 17/8, 11/4 | Clear; commit actual 1/2 s pair |

The final actual accepted current is 11/4 A, below 23/8 A.
After two further issued trials, the actual current time has reached the
historical right endpoint, hence `RefinedIntervalClear`, not
`Localized`. The old 3 A sample is retained only as historical bracket
evidence, not inserted into the new accepted trajectory.

## Work, cancellation and transactional boundary

Only the dedicated localizer lane adds these genuine paid operations:

| Phase | Actual incremental work | When |
| --- | ---: | --- |
| LocalizerValidate | 64 | After existing authentication, before genuine GuardValidate64 and Start128. |
| LocalizationPlan | 64 | Each nonterminal advance, before actual next-knot and ordinary Plan/Grid. |
| LocalizationDecision | 64 | Only after an actual estimator-accepted pair passes the real guard reads, before ordinary Decision64. |

Existing GuardRead32 per actual scalar, ordinary Plan64, actual eligible
Grid32 checks, actual N3a trial work and ordinary Decision64 remain.
Cancellation barriers and seals are the same metered authority mechanism.
A failed entry/authentication returns the genuine original token without
additional validation work; an invalid localizer width, invalid guard,
or Start failure returns it with the actual paid prefix and typed error.
A one-short or cancellation failure during the local plan retains the
prior history and caps and does not silently rearm. A one-short or
cancellation failure during the precommit local Decision, or the following
base Decision, retains the previously committed pair and releases the
private trial states. Genuine sealed proposed decision evidence remains
available even when the later base Decision fails, without advertising a
committed new bracket or new state. No postcommit charge or cancellation
test pretends a genuinely committed clear pair can be undone.

The localizer adds no numerical buffer owner, second solve, unmetered
heap ownership, arbitrary grid interpolation or separate controller
restart. Its resource quote includes bounded actual local policy,
historical bracket/caps, progress, private/retained base state authorities,
paid and cold error/cleanup phase roles. This is an explicit metadata
model rather than an estimate of process RSS or total stack usage.

## Reproduce independent checks

See the independent [source-free validation manifest](../validation/native-adaptive-guard-localizer/README.md)
and these actual public/paid-boundary tests. Build/run offline:

```sh
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_adaptive_guard_localizer_public_v
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_mna_adaptive_be_guard_localizer_resource_public
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --lib n4b_
cargo test --release --locked --offline --features runtime-scalable-value-experimental \
  --test native_adaptive_guard_localizer_public_v guard_100k_actual_connected -- --ignored
```

The last case exercises a true connected 100,000-node equilibrium and
one actual scalar guard coordinate; it is a bounded verification case
rather than an arbitrary-size nonlinear localization guarantee.

This remains a dedicated direct Rust API. The ordinary N4a guarded and
N3e adaptive file/CLI and existing schema4 outputs are not changed into
localizer interfaces. Multiple prioritized guards, event reset actions,
topology transitions, consistent right-continuous event states and general
continuous-root certification remain separate capabilities.

## 中文说明

N4b 在 N4a 真实方向性状态守卫之上加入受限的**离散跨越区间缩步定位器**。
它仍使用同一个原生 MNA/DAE 自适应后向欧拉求解器、真实全步/半步试算及
物理审计，每次 advance 最多真实发起一次试算。首次跨越后原当前和相邻
已接受历史保持不变，前次真实右端只作为历史证据和时间上限；下一次以
前次真实试算中点为更严格的目标上限，从保留的真实状态重新求解。不会
直接采用前次未提交的中间/最终状态，也不通过插值或第二套求解器计算根。

定位策略 `NativeMnaAdaptiveBeGuardLocalizerPolicyV1` 的
`time_tolerance` 是严格正且有限的时间宽度容差，
`max_localization_attempts` 明确限定首次真实跨越之后实际发起的进一步
试算次数（包括真实拒绝与下层失败），不会重置原控制器尝试次数、最小
步长、最大步长及真实驱动节点上限。定位状态和底层控制器真实状态分开，
后者可能停在 GuardCrossing，等待真实授权计划后才能内部继续。

真实新试算发生跨越且真实相邻样本的外向上界宽度不超过容差时，报告
`Localized`，但不提交未接受的候选事件状态。真实新试算未跨越时只能
提交这次真实求出的相邻状态；继续到历史右端且没有新的实际样本跨越，
报告 `RefinedIntervalClear`（细化离散轨迹在该窗口清除，不是连续时间
或更广范围无事件保证）。次数、最小步长或不可表示网格阻止进一步工作时
明确停止，不制造定位成功。最后一次允许的真实定位/到达上限清除具有
实际成功优先权；若只真实提交了一段清除轨迹而上限尚未到达，则保持该
新真实状态并报告未解决的次数限制，不虚构回滚。

独立算例使用 R=L=1、真实初始 [1,−2,1] 和第一段 V(t)=1+8t：

- 2 V 上升守卫，要求时间宽度 1/32 s。真实试算目标依次为
  1/2、1/4、1/8、1/16、1/8 s；第四轮清除并真实提交到 1/16 s，
  第五轮得到真实相邻区间 [3/32,1/8]，宽度 1/32 s，原已接受当前仍为
  1/16 s，而不是伪造一个 1/8 s 的已接受事件状态。
- 23/8 A 电感电流上升守卫，原宏步真实样本 1、7/4、3 A 产生跨越；
  重新求解两个更细宏步后，真正到达 1/2 s 时电流是 11/4 A，低于阈值。
  正确结果为 `RefinedIntervalClear`。旧的 3 A 只保留为历史证据，
  不能冒充新轨迹的符号或跨越。

新增真实资源工作为 LocalizerValidate64、每个非终止 advance 的
LocalizationPlan64、以及真实估计接受且守卫通过读取后的
LocalizationDecision64。它们通过同一实际授权、取消和密封机制，
原 GuardValidate64、Start128、GuardRead32/次、真实试算与 Decision64
仍保持。选择的真实定位结果只有在原 Decision 成功后才持久化；任何预算
不足或取消保留已真实密封的证据和实际先前历史，未提交状态被释放，
不会在真实状态提交之后再收费并谎称可撤销。错误包含实际底层和定位阶段
凭证，不隐藏已经发生的试算。

此接口目前为原生 Rust 宿主入口，不改原文件 CLI 和 schema4，也不声称
已经实现连续时间根、事件状态重置、多守卫优先级或拓扑切换。

## Actual local verification

Final Linux optimized CLI SHA-256
`9d7a361ba3c46ee19ac18cd22716e2d64908657cda108b7bc71c9f582a065620`.
Nine independent ordinary numerical groups, five public resource groups and
two private paid cancellation groups passed in standard Debug and optimized
builds. The sixteen ordinary targeted optimized tests also passed directly
on 1 MiB test stacks, without increasing the standard Debug stack. The
separate actual connected 100,000-node, 200,000-coordinate case passed both
profiles, one selected guard with three actual scalar reads and total
actual ledger work 1,377,214,362. No universal timing or MATLAB comparison.

The actual voltage localization achieved the outward discrete width 1/32 s
with the previously committed current remaining at 1/16 s, including the
last-allowed-trial success boundary. The actual branch-current counterexample
reached the historical ceiling at 1/2 s with 11/4 A below 23/8 A; the original
crossing did not survive the refined trajectory. No synthetic event state
was committed. Exact limit/minimum step, one-short and cancellation tests
preserved actual issued/completed counts, prior history and sealed receipts.
No plan/decision was charged after a genuine state commit.

All 80 historical fixed-wire lanes plus 82 actual unguarded adaptive
CLI cases, including both connected 100,000-node carriers, preserved raw
stdout/stderr/status and real resource fields byte-for-byte. Separate old
80 digest replay also passed. Final default **1,373** and expanded **1,411**
Rust tests passed with zero failures, 50 explicitly ignored (new scale run
separately), along with 49 acceptance checks, strict format and default/
no-default/expanded Clippy, offline WASM generation and six Node checks, CLI
and historical raw output gates. New real localizer gates are included in
Linux CI. N4a standard and opt-in GitHub CI both passed; N4b remote results
are not inferred from local gates.
