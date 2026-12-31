# Native adaptive guard checked-endpoint retention (N4c2a)

[English](#interface) · [简体中文](#中文说明) ·
[Discrete guard localizer (N4b)](NV-NATIVE-MNA-ADAPTIVE-GUARD-LOCALIZER.md) ·
[Shared adaptive BE trial](NV-NATIVE-MNA-ADAPTIVE-BE-TRIAL.md) ·
[Direct driven Event (separate N4c1)](NV-NATIVE-MNA-DRIVEN-EVENT.md)

The opt-in native Rust endpoint localizer extends the existing N4b discrete
guard localizer to retain two **genuine private accepted half-step tokens**
when a second-leg crossing is narrow enough: the midpoint as the left
witness and the macro fine endpoint as the right witness. The right
endpoint is the actual state checked by the existing step-doubling error
estimator. The source, physical audit, solver, guard, trial, plan and
decision all use the existing shared implementation. No extra trial,
numerical owner, state copy or repin is created for retention.

The pending pair is deliberately separate from the established rolling
current/older pair. It is not a continuous root, a post-event result or
an accepted state fabricated from an earlier public bracket. **Only this
opt-in scope, started before localization, can retain the actual tokens.**
The ordinary N4b localizer retains its original sampled bracket semantics
and discards the private crossing pair.

## Interface

The public Rust namespace is `ruat::resource_context_v1::ledger_v1`.

- `quote_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(request, slots)`
  and `create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(request, slots, cancel)`
  provide the explicitly scoped resource quote and actual context plus
  `NativeMnaAdaptiveBeGuardEndpointLocalizerPermitV1`. Its `adaptive_mut()`
  and `drive_pwl()` borrow the genuine nested authorities; no unrelated
  driven permit or copied lineage sequence is created.
- `JobBudgetV1::begin_native_mna_adaptive_be_guard_endpoint_localizer_v1`
  consumes the actual previous accepted driven token and takes the same
  structure, program, adaptive BE policy, guard, localization policy and
  cancellation arguments as the ordinary N4b begin. It returns an opaque
  endpoint cursor and the actual ordinary localizer begin receipt.
  A failing begin returns the original authentic token with the typed error.
- `JobBudgetV1::advance_native_mna_adaptive_be_guard_endpoint_localizer_v1`
  attempts at most one real lower numerical trial per call and returns
  `NativeMnaAdaptiveBeGuardEndpointLocalizerAdvanceReceiptV1`. Its
  `localizer` field contains the full actual guarded/localization receipt;
  `status` reports the endpoint-specific status. `retained` is present
  only on the actual successful transfer of the pair and contains the
  real midpoint and endpoint lineage and owner IDs. Errors preserve the
  full typed existing lower error and the actual persistent endpoint status.

For a genuine previously accepted Initial state, actual compiled structure,
authenticated old drive program and caller policies:

```rust
use ruat::resource_context_v1::ledger_v1::*;

let (mut cursor, begin_receipt) =
    job.begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
        &mut permit, &structure, &program, initial,
        adaptive_policy, guard, localization_policy, &cancel,
    )?;
let round = job.advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
    &mut permit, &structure, &program, &mut cursor, &cancel,
)?;
if let Some(pair) = cursor.pending_endpoint() {
    let fine_descriptor = pair.endpoint_descriptor();
    let fine_values = pair.endpoint_as_slice();
    // Actual held fine state, not a root or post-event state.
}
```

This schematic example assumes an error-handling context preserving the
original token returned on unsuccessful begin. The
[complete public test](../tests/native_adaptive_guard_endpoint_public_v.rs)
constructs the actual resources, performs Initial acceptance, creates the
endpoint cursor, iterates it and inspects real receipts.

The opaque cursor exposes the same current, older, counters, next step,
guard, localization attempt count, last sampled bracket, ceiling and
retry-cap getters as the old localizer. The additional
`pending_endpoint()` returns a borrowed
`NativeMnaAdaptiveBeGuardPendingEndpointV1`, containing the actual
midpoint and endpoint. Its read-only methods are:

- `midpoint_descriptor()`, `endpoint_descriptor()`: actual immutable
  accepted state/program descriptions;
- `midpoint_values()`, `endpoint_values()`: the actual held immutable
  F64 pins;
- `midpoint_as_slice()`, `endpoint_as_slice()`: their actual values.

No public constructor, mutable ordinary cursor conversion, clone or accepted
token extraction is provided for this pending pair. Consuming
`into_parts()` returns the original rolling current, optional older token,
and optional opaque pending pair. Dropping the cursor/pending pair releases
the genuine retained pins through normal ownership. A future bounded
handoff to N4c1's direct Event continuity transaction would have to use the
same actual nested driven authority and consume authentic pending evidence;
that Event handoff is **not** implemented by N4c2a.

## Eligibility, chronology and terminal states

The ordinary accepted macro trial already solves a coarse BE step and two
real half-steps. The actual error estimator compares coarse versus fine,
**not** coarse versus midpoint. The one directional guard uses actual
samples at the previous, midpoint and fine states, stopping at its first
discrete crossing.

The paid localization decision qualifies an endpoint only if:

1. the actual underlying adaptive macro trial passed its estimator and
   genuine lower physical audits;
2. the first actual crossing uses samples (1,2), i.e. midpoint → fine,
   with their authentic adjacent time/lineage/owner identities;
3. the actual outward-rounded bracket width is at most the requested
   represented positive time tolerance.

Only after the genuine ordinary base Decision64 is paid, sealed and applied
does the opt-in endpoint phase infallibly move the actual midpoint and
fine tokens to the pending pair. There is no additional fee, numerical
operation, cancellation check, allocation or fallible handoff after this
commit. The rolling pair does not advance, and the base status remains
`Stopped(GuardCrossing)`. The actual issued/completed counters include the
trial, but its rolling accepted/rejected counters do not change.

If the first crossing uses samples (0,1), i.e. previous → midpoint, a
small bracket width alone cannot justify retaining that midpoint as the
endpoint: the macro estimator checked fine, not midpoint. Therefore both
private states are discarded. The historical crossing sets the same
ceiling and authentic midpoint retry cap as N4b. Subject to actual policy
limits, the next call re-solves from the retained earlier accepted state
on a truly smaller macro grid. There is no reuse or reconstruction of the
discarded midpoint. A wide second-leg crossing similarly retries with a
real smaller target.

If a crossing disappears on a newly solved grid, normal clear progression
commits only the actual new midpoint/fine pair. Reaching the historical
ceiling with no new sampled crossing yields `RefinedIntervalClear`, not
a fabricated root and not proof of global or continuous event-freedom.
A rejected estimator or lower failure creates no guard retention.

| Status | Meaning |
| --- | --- |
| `Ready` | Actual work or an authenticated smaller-target retry remains possible. |
| `Finished` | Ordinary end reached with no active crossing window. |
| `EndpointReady` | Actual qualifying midpoint/fine pair is held separately from the original rolling pair. |
| `RefinedIntervalClear` | Actual newly solved progression reached the historical crossing ceiling clear, no pending pair. |
| `Stopped(code)` | Actual policy limit, representability problem or typed failure; no fabricated endpoint. |

The original limits remain separate: global issued attempts, additional
localization attempts after the first genuine crossing, minimum step and
representable equal half-steps, authored knot/end and actual rejection
shrinkage. A last-allowed qualifying second-leg result or an actual clear
commit at the ceiling wins; a first-leg narrow crossing with zero further
localization attempts remains unresolved. A terminal repeat authenticates
the original context/job/permit/program and actual current, then returns
the same status without fresh paid work, trial or retention receipt. The
pending pair remains held; an authentication/cancellation failure on a
terminal repeat does not invalidate the existing pair.

## Independent discrete reference cases

The [independent Fraction oracle](../validation/native-adaptive-guard-endpoint/endpoint_oracle.py)
emits the [frozen reference JSON](../validation/native-adaptive-guard-endpoint/reference.json).
The synthetic circuit is one actual V/R/L node, R=L=1, Initial [1,-2,1],
with authored V(t)=1+8t until t=1/2 s. Values below are independent exact
rational references in the order [node voltage, source current, inductor
current], not uploaded future accepted states. For positive step h,
i_L,new=i_L,old+h V_new and i_V=−(V+i_L).

### 1. Real second-leg endpoint, on the last allowed attempt

Initial macro h=1/8 s, rising node-voltage guard at 2 V, requested width
1/16 s, zero further localization attempts, one total issued attempt.

| Actual trial role | Time (s) | Exact reference |
| --- | ---: | --- |
| Coarse (not retained) | 1/8 | [2, -13/4, 5/4] |
| Midpoint (retained left) | 1/16 | [3/2, -83/32, 35/32] |
| Fine (retained right) | 1/8 | [2, -103/32, 39/32] |

The actual first crossing is second-leg and the width exactly 1/16 s.
The real midpoint and fine owner IDs match trial steps 1 and 2 and the
retention receipt. Status is EndpointReady, even though no more attempts
are permitted. Original rolling Initial remains at t=0; no later state
is held or manufactured.

### 2. Narrow first-leg crossing must re-solve

Same h=1/8 s and width1/16 s, but guard is rising 3/2 V. The first crossing
is previous→midpoint; the original actual midpoint (I_L=35/32=140/128 A)
and macro fine are discarded despite acceptable width. With one further
attempt permitted, the real cap is 1/16 s and a fresh macro trial is made
from the original Initial.

| Fresh actual step | Time (s) | Exact reference |
| --- | ---: | --- |
| New midpoint | 1/32 | [5/4, -293/128, 133/128] |
| New fine | 1/16 | [3/2, -331/128, 139/128] |

The new first crossing is second-leg, width1/32 s, and the actual new
fine endpoint's current differs from the discarded midpoint. New actual
owner/lineage identity is verified. The last permitted attempt succeeds;
separate controls with zero localization attempts, one global attempt or
minimum h=3/32 s return honest LocalizationLimit, AttemptLimit or MinStep,
respectively, and hold no pending endpoint.

### 3. An observed crossing can disappear after real refinement

Set rising inductor-current guard at 27/16 A, initial h=1/2 s, requested
width1/4 s. Actual coarse trial endpoint current is 7/2 A, but it is
not a guard sample. Original midpoint current 7/4 A and fine 3 A produce
a first-leg crossing. That midpoint is unqualified for retention. A
fresh actual macro trial from Initial uses cap1/4 s. Its new midpoint
current is 5/4 A at1/8 s, and fine current is 13/8 A at1/4 s, both below
27/16 A. The result is **RefinedIntervalClear**, new actual pair committed
to rolling state and no pending endpoint. The old bracket is historical
evidence, not a sign attached to the new trajectory.

Separate independent tests check actual estimator rejection (no guard
samples or retention), limit handling, prior and owner recovery, terminal
authentication and opaque consuming extraction.

## Resource accounting and reproduction

No new numerical allocation, repin or retention work fee is added.
Existing N4b paid scopes remain exact: LocalizerValidate64, GuardValidate64,
Start128; LocalizationPlan64 for a nonterminal attempt, actual next-knot
lookup, Plan64, Grid32 per actual checked candidate, one actual native BE
trial, GuardRead32 per actual read, LocalizationDecision64 after actual
accepted-estimator/guard evidence, and genuine base Decision64. An ineligible
first-leg crossing incurs only the existing actual trial/guard/decision
charges, drops the private pair and possibly permits a new separately paid
trial. All numbers are work credits, not wall-clock predictions.

The dedicated
`NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_LOCALIZER_METADATA_ROLES_V1`
and
`NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_LOCALIZER_METADATA_SHELL_BYTES_V1`
price actual wrapper/pending pair slot, actual phase/receipt deltas and
terminal return/cleanup. The latter cannot run another lower trial while
the terminal pair is held. The ordinary N4b quote remains unchanged.
The independent resource tests use actual owner/pin/reservation ledgers;
they verify exact metadata admission and one-byte-short rejection, an
actual base Decision64 work-short refusal after a successful localization
proposal, and real paid-stage cancellation. No pending state is fabricated
on failure, prior history remains authentic, and actual issued/completed
lower counts and paid prefix are not rolled back fictitiously. The seven
private cancellation lanes exercise real live checkpoints. The actual
matching numerical/resource/private test targets passed the local debug
check; optimized/full/remote gate status is recorded separately as
verified, not inferred from these focused cases.

Reproduce from the repository root (the Python oracle emits the independent
reference to standard output):

```sh
python validation/native-adaptive-guard-endpoint/endpoint_oracle.py | cmp - validation/native-adaptive-guard-endpoint/reference.json
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_adaptive_guard_endpoint_public_v
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_mna_adaptive_be_guard_endpoint_resource_public
RUST_MIN_STACK=8388608 cargo test --locked --offline \
  --features runtime-scalable-value-experimental --lib \
  n4c2a_r_actual_fine_retention_paid_commit_cancellation
```

The optional stack setting is for the test-thread harness, not a runtime
performance or scale claim. This stage does not enable Event execution from
the retained pair, continuous root location, automatic switching,
storage reset/impulse, topology changes, CLI events, or MATLAB/Simulink
parity.

## Independent connected-scale supplement

A separate post-implementation [independent integer/Fraction oracle](../validation/native-adaptive-guard-endpoint/scale/scale_oracle.py) specifies a genuine 100,000-node connected ring with 254,054 physical resistors, 50,000 non-ground capacitors and 100,000 driven current sources (404,054 devices; 150,000 unknowns). It constructs an exact normalized direction with norm 512, a nontrivial changing voltage guard and full-coordinate references. The actual coarse and both half-step solves each use a real correction. Both retained physical states, every coordinate, energy and actual owners pass: midpoint source = resistor power 920,896 W, fine 1,456,672 W, capacitor energy 25,000 J unchanged. The real guard moves 1 → 1.5 → 2 V across a threshold of 7/4 only on the second leg.

The explicit ignored [scale regression](../tests/native_adaptive_guard_endpoint_scale_public_v.rs) passed independently in Debug and optimized binaries and under a 1 MiB optimized test thread. These are bounded correctness checks, not performance comparisons or general convergence evidence. The full local quality gate passed: 1,389 default and 1,427 expanded tests, zero failures, 52 ignored scale/other cases (the new scale case executed separately), 49 acceptance checks, strict formatting/Clippy, offline WASM and six Node checks, and CLI smoke. All 162 prior fixed/adaptive CLI raw results, payment receipts and exit statuses replayed byte-for-byte. The existing physical tolerance was not changed.

## 中文说明

N4c2a 在原 N4b 离散守卫定位器上提供专用、提前启用的原生 Rust 终点保留
范围。只有一次真实宏步估计接受、真实方向守卫首次跨越位于**中点→细步终点
第二段**且实际外向区间宽度满足目标时，才在原基础 Decision64 真实密封并提交
决策后，将这两个实际半步求解状态直接移动到不透明待用状态对中。中点是左证据，
细步终点是原有步长加倍误差估计实际核验的右证据。原滚动 current/older 不变；
不复制数据、不重新 pin、不额外求值或收费，不存任何跨越右端之后的状态。

专用接口：
`quote_native_mna_adaptive_be_guard_endpoint_localizer_context_v1` /
`create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1`；
`begin_native_mna_adaptive_be_guard_endpoint_localizer_v1` /
`advance_native_mna_adaptive_be_guard_endpoint_localizer_v1`。接口使用真实
嵌套驱动授权并共享原谱系。每次 advance 至多一次真实下层试算。回执包含完整
原定位回执、专用状态和仅本次实际保留时存在的两个真实 owner/lineage ID。
`pending_endpoint()` 仅借用真实不透明状态对，可以读取实际描述符、pin 或
数组值；`into_parts()` 消耗游标，返回原滚动状态及可选不透明待用状态对，
不提供可任意重建或直接提取接受令牌的入口。终止后重复调用仍需真实认证，
但不产生新计划、试算、收费或保留回执。原普通 N4b 行为不变。

若第一次跨越发生在**前一状态→中点第一段**，即使宽度已足够小也不可保留，
因为原宏步估计核验的是细步终点，而不是这个中点。必须丢弃实际私人候选状态，
以原真实状态、真实中点上限重新进行严格更小的试算。若次数、最小步长或可表示
网格不允许，真实停止，不凭空生成终点。新试算跨越消失、且真正在历史右端清除
时，结果为 `RefinedIntervalClear`，只提交新的真实滚动状态，不把旧符号套到
新轨迹。最后一次允许的真实第二段合格结果或真实到达上限清除优先成功。

独立 V/R/L 算例初始 [1,−2,1]、R=L=1、V(t)=1+8t；顺序为节点电压、V 源
支路电流、电感电流：

1. h=1/8 s，上升电压阈值2 V，宽度1/16 s。实际第二段中点 [3/2,−83/32,35/32]
   @1/16 s、细步 [2,−103/32,39/32] @1/8 s 被真实保留；原滚动 Initial
   仍在0 s。即使已是最后允许的一次也取得 `EndpointReady`。
2. 阈值改为3/2 V，第一次跨越在第一段，宽度虽合格仍丢弃旧状态。实际缩步
   至1/16 s 后，中点 [5/4,−293/128,133/128] @1/32 s、细步
   [3/2,−331/128,139/128] @1/16 s，真正新细步电流139/128 A，不是被
   丢弃中点的140/128 A。新第二段宽度1/32 s，真实保留。零细化次数、全局
   一次尝试和严格最小步长另作真实拒绝验证。
3. h=1/2 s，上升电感电流阈值27/16 A。旧实际中点7/4 A（第一段跨越）不合格，
   缩步1/4 s 重算后，中点5/4 A、细步13/8 A，均低于阈值；真实到历史
   上限清除，`RefinedIntervalClear` 且无待用状态对。

资源仍为原有真实 LocalizerValidate64/Plan64/Decision64、GuardRead32/次、
原始实际试算及基础 Decision64 等有序工作收费，保留本身无新费用；专用元数据
按实际包装及待用状态对角色计算。独立资源测试覆盖精确准入和少一字节拒绝、
真正基础 Decision64 少一份工作预算、真实七类取消边界及所有权清理。失败不
伪造待用状态或把真实已付前缀/谱系回滚成不存在。复验命令见上。

这不是连续根、自动切换或事件后的状态，也没有开启命令行事件。已保留的真实
状态对与原驱动权限为后续 N4c2b 的受控 N4c1 同一时刻 Event 接续提供底座；
**N4c2a 本身尚不执行该接续**，不宣称自动拓扑事件、储能重置、冲量、
MATLAB/Simulink 对等或全面收敛。


### 独立真实规模补充

真实十万连通环网，254,054个电阻、50,000个非接地电容、100,000个驱动电流源（共404,054器件、15万未知量）。三个真实校正试算的全坐标及真实所有权通过独立整数/Fraction参考，实际守卫1→1.5→2V只在第二段跨越7/4V；源与电阻功率中点920,896W、细步终点1,456,672W，电容储能25,000J不变。Debug、优化版、1MiB优化线程均通过，162组旧实际CLI输出、计费和退出状态逐字节保持。无新求解器、没有放宽物理容差，不声称普遍收敛或性能优势。
