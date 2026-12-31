# Native adaptive guard endpoint → direct driven Event (N4c2b)

[English](#interface) · [简体中文](#中文说明) ·
[Actual checked endpoint retention (N4c2a)](NV-NATIVE-MNA-ADAPTIVE-GUARD-ENDPOINT.md) ·
[Direct driven Event (N4c1)](NV-NATIVE-MNA-DRIVEN-EVENT.md)

A Rust caller can explicitly consume an actual N4c2a checked-endpoint
localizer cursor and request one N4c1 Event at its genuine retained fine
endpoint's time. The handoff uses the actual nested driven authority,
original shared MNA solver, physical audit, right-program sample and
publication machinery. It does not locate a continuous root, automatically
change a program or rearm a controller, change topology, reset a storage
state, infer an impulse or introduce an Event CLI/wire format.

**Every failure returns the exact original cursor**, with its rolling and
pending states, counters, time-cap and history intact. Only after genuine
Event publication succeeds does the consuming handoff release the old
cursor's actual rolling/pending pins. The returned Event token is the only
new accepted state from this handoff. The caller's guess, structure and
live programs are borrowed, not consumed.

## Interface

Public namespace: ruat::resource_context_v1::ledger_v1.

- **quote_native_mna_adaptive_be_guard_endpoint_event_context_v1(request, slots)**
  and **create_native_mna_adaptive_be_guard_endpoint_event_context_v1(request, slots, cancel)**
  provide a dedicated resource quote and actual context plus
  NativeMnaAdaptiveBeGuardEndpointEventPermitV1. Its endpoint_mut()
  borrows one genuine endpoint-localizer authority for the existing Initial,
  begin and advance operations. Its nested adaptive_mut().driven_mut()
  is the same driven lineage used by the Event and any later explicit
  BE/BDF2 operations.
- **accept_native_mna_adaptive_be_guard_endpoint_event_v1** on JobBudgetV1
  takes the combined permit, actual compiled structure, pinned guess, old
  live program, distinct right live program, **owned actual endpoint
  cursor**, GMRES policy, nonlinear policy and cancellation signal.
  There is no Event target-time or substitute-previous-state argument.
- Success returns (NativeMnaDrivenAcceptedStateV1, NativeMnaAdaptiveBeGuardEndpointEventReceiptV1).
  Failure returns (NativeMnaAdaptiveBeGuardEndpointLocalizerV1, NativeMnaAdaptiveBeGuardEndpointEventErrorV1).
  The caller owns the full original cursor again on failure. The successful
  receipt's bracket is the actual qualifying protected localizer bracket,
  with real left/right samples and outward width. Its event field is the
  complete existing N4c1 Event receipt, with actual old/right programs,
  right sample, lower numerical/physical evidence, state and paid
  time/publication receipts.

Using the same combined permit throughout (schematic, after the caller
has constructed a real job, structure, programs, Initial token and policies):

```rust
let (mut cursor, begin_receipt) =
    job.begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
        permit.endpoint_mut(), &structure, &old_program,
        initial, adaptive_policy, guard, localization_policy, &cancel,
    )?;
// Advance while actually Ready; handle actual errors and limits.
let round = job.advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
    permit.endpoint_mut(), &structure, &old_program, &mut cursor, &cancel,
)?;
if cursor.status() ==
    NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1::EndpointReady
{
    match job.accept_native_mna_adaptive_be_guard_endpoint_event_v1(
        &mut permit, &structure, &event_guess, &old_program,
        &right_program, cursor, gmres_policy, nonlinear_policy, &cancel,
    ) {
        Ok((event, receipt)) => {
            // Actual Event at the fine endpoint time, not an inferred root.
            // Old cursor consumed. Explicit future BE is now possible.
        }
        Err((original_cursor, error)) => {
            // Still owns its actual prior and pending states.
            // Inspect error; retain cursor for an allowed retry.
        }
    }
}
```

The [complete public test](../tests/native_adaptive_guard_endpoint_event_public_v.rs)
constructs real pinned inputs and actual Initial, localization, retry,
consuming Event and explicit BE/BDF2. The schematic begin assumes an
error-handling context preserving the real returned Initial token on an
unsuccessful begin.

## Actual eligibility and transaction boundaries

An ordinary N4b sampled bracket, detached pending object extracted via
into_parts(), guessed root or reconstruction from a description/owner ID
cannot replace the actual endpoint cursor.

The original actual rolling state, structure and old live program are
authenticated against the real context, job, permit and cancellation
signal, even on an ineligible cursor. Only EndpointReady with a real
pending pair may proceed. The protected relation then verifies the actual
localizer status, stopped base crossing, bracket and ceiling, and genuine
adjacent lineage, time, step, owner and source/program relations of
original rolling state, midpoint and fine. It verifies the qualifying
second leg, finite outward width and existing paid directional guard
evidence. There is no fresh numerical guard read or re-solve.

The shared N4c1 bind authentically verifies the real fine as previous,
actual guess/source/structure and old program. Within that real bind, the
actual auxiliary midpoint and any rolling older pin are authenticated
against the same source/job/lineage authority **before right sampling**.
The right live program must bind the same structure generation and have a
distinct drive owner generation roster. Matching values in a different
genuine generation are allowed; reusing the identical generation is
Bind/RightProgram/SameProgram.

One actual right PWL sample is taken at the retained fine state's exact
raw time, with genuine exact-knot or interpolation evidence. The old
program is not resampled. N4c1's shared Event method uses the fine
predecessor's actual C differential voltage and L branch current for
continuity, then performs unchanged strict 64-EPS independent
instantaneous physical acceptance. There is no implicit coefficient,
zero h, elapsed work, interval energy, integration damping, reset or
impulse. Event's method is Event, h_bits=None, predecessor lineage is the
actual fine's, step index is fine+1 and time bits equal fine's. The shared
permit assigns the next unique lineage.

The actual sample and lower scratch are released through the existing
Event path. Only when genuine final Publish/final admission succeeds does
the wrapper release the old cursor's real pins and return the actual token
and receipt. No added payment, cancellation check or fallible numerical
action follows publication. The wrapper separates preflight, genuine
lower and final wrapping with one bounded inline outcome slot, rather than
duplicating large owning results or adding an untracked heap.

### Refusal and retry

| Error variant | Meaning |
| --- | --- |
| Preflight { error } | Actual original rolling/context/job/program authentication or cancellation failed. |
| NotEndpointReady { status } | Authenticated cursor has no eligible pending pair. |
| Invariant | Protected private relation contradiction; no fabricated lower evidence. |
| Event { error } | Actual N4c1 typed old/right auth, sample, numerical, physical or paid-publication failure. |

An authenticated Ready, Finished, RefinedIntervalClear or unresolved
Stopped cursor cannot enter Event even if it has historical bracket
evidence. Wrong/foreign old-program preflight takes priority over
ineligible status. Wrong/foreign right program, same program, real exterior
sample, lower nonlinear/physical refusal or cancellation returns the
whole original cursor. Metadata-only refusal costs no numerical work;
when genuine lower work occurred, its actual paid prefix remains spent.
Failed Event publication consumes no Event lineage. Genuine successful
retry uses the same live endpoint and shared sequence, not a recreated
prior.

After success there is no adaptive cursor to resume. Explicitly request a
strictly later BE under the new program; subsequent BDF2 can use the
genuine adjacent BE/Event history. Immediate BDF2 with Event as previous
is InvalidHistoryPhase before h access. Same-time BE and BE under the
old program are rejected. There is no automatic zero-step BDF2 or rearm.

## Independent worked evidence

The [independent Fraction oracle](../validation/native-adaptive-guard-endpoint-event/handoff_oracle.py)
emits the [exact reference JSON](../validation/native-adaptive-guard-endpoint-event/reference.json).
The real V test uses genuine immutable resource pins and actual solver
acceptance, not an injected accepted future-state array.

### 1. Genuine retained fine → same-time Event → explicit BE/BDF2

One-node V/R/L, R=L=1; actual original Initial [1,−2,1], PWL voltage
V(t)=1+8t until 1/2 s. State order [node voltage, source branch current,
inductor current]. The actual N4c2a h=1/8 s macro trial, 2 V rising
voltage guard and width 1/16 s retain the genuine second-leg private
midpoint/fine on the last permitted attempt. Original rolling Initial
remains at t=0. The new live right program is constant V=3 V,
actually interpolated at t=1/8 s in the numerical case; exact-knot and
interpolation variants are exercised by the resource case.

| Actual phase | Time (s) | Independent exact reference |
| --- | ---: | --- |
| Original Initial | 0 | [1, −2, 1] |
| Retained midpoint | 1/16 | [3/2, −83/32, 35/32] |
| Retained fine | 1/8 | [2, −103/32, 39/32] |
| Consuming right Event | **1/8** | [3, −135/32, 39/32] |
| Explicit new-program BE | 1/4 | [3, −147/32, 51/32] |
| Explicit new-program BDF2 | 3/8 | [3, −159/32, 63/32] |

Event uses the actual retained fine's lineage and history owner, not the
original Initial or midpoint. L current is 39/32 A on both sides.
Instantaneous source power 405/32 W equals resistor 9 W plus inductor
117/32 W; stored L energy is 1521/2048 J. Physical interval energy is
absent. The later true BE and BDF2 have their normal elapsed-time receipts.

Metadata-only cancelled/incorrect old-program and actual wrong/right/same
program calls preserve the full cursor. A real right-domain exterior sample
failure also preserves it but retains the actual paid lookup prefix.
A subsequent genuine consuming success releases old pins. The resource
case independently compares the actual fee to an equivalent direct Event;
an adequate caller-owned Event guess shares its true numerical owner with
the returned token, not a fabricated extra owner. A still caller-owned old
Initial owner remains live until the caller releases it.

### 2. Incompatible true continuity, real refusal, compatible retry

Two nodes a/b share one real circuit: at a, parallel ideal V=1 V,
C=1 F with initial differential 1 V and R=1 Ω; at independent b,
R=1 Ω and current source I(g,b)=1+8t A. State order [v_a,v_b,i_V,i_C].
Actual left Initial [1,1,−1,0], actual midpoint [1,1.5,−1,0], actual
fine [1,2,−1,0]. Only scalar b changes during real BE so the guard
localizes a genuine checked fine at t=1/8 s without creating an
incompatible left storage state.

A new right program forces V(a)=2 V and I(g,b)=2 A; this is incompatible
with actual capacitor continuity 1 V. The real Event samples and evaluates
then refuses through genuine Solve/Physical evidence, rather than a
synthetic preflight contradiction. Full original cursor and true owners
remain, no new Event lineage.

A different compatible genuine right generation V(a)=1 V and I(g,b)=2 A
publishes actual Event [1,2,−1,0] using the same fine: stored capacitor
energy 0.5 J, actual source power and resistor absorption each 5 W, zero
capacitor absorbed power, absent interval energy. The failed lower is
not silently reset or hidden.

### 3. Historical bracket is not an endpoint

Actual first-leg narrow Ready/stopped tests and a genuine refinement
which clears the earlier crossing have historical evidence but no genuine
eligible pending pair. They return NotEndpointReady after base auth, no
new numerical cost or trial. Wrong old program fails preflight instead.

## Resource accounting and verification

Dedicated
NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_EVENT_METADATA_ROLES_V1 and
NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_EVENT_METADATA_SHELL_BYTES_V1
price prior endpoint-localizer roles, live whole cursor, actual caller/
guess references, actual supplemental bind, single inline outcome slot
and final success/failure move or cleanup. Ordinary prior scopes retain
their original role shapes. No concurrent adaptive trial while consuming
a terminal endpoint. These are inline lifetime bounds, not stack/RSS or
wall-clock performance guarantees.

No added handoff work/payload charge, extra localizer plan/guard/Decision
or old sample. Real work equals existing N4c1 ValidateTime64, actual right
PWL lookup/sample, actual numerical evaluation/correction and physical
audit, and genuine Publish64, without implicit coefficient pool. Physical
scan16/device, Event arithmetic320/device, driven cursor8/device, 3/node,
final1 and real controlled/diode additions remain. The resource test
independently verifies direct Event fee equality for real exact/interpolated
paths, true one-short publication returning the full cursor, exact
metadata/one-byte-short admission, actual owner/pin and payload accounting
and fee-free metadata-only failures.

Private paid probes cover ten real cancellation lanes at actual time,
right lookup/interpolation, Event storage stamp/physical audit, repin,
publication and final admission, verifying actual paid prefix,
fine-history owner and genuine sample activity. Cancelled publication
does not consume the original cursor or fabricate a new Event.

Independent numerical V3, public resource R3 and private paid-boundary R1 passed normal-stack Debug and optimized builds; V3/R3 additionally passed direct optimized 1 MiB test threads. A separate post-code [connected scale supplement](../validation/native-adaptive-guard-endpoint-event-scale/README.md) actually ran the same 100,000-node, 404,054-device, 150,000-unknown ring through three corrected BE solves and one corrected same-time Event. All coordinates and ownership transitions checked; source/resistor power 2,921,440 W and capacitor energy 25,000 J unchanged. Debug, O3 and direct O3 1 MiB all passed. Full local gates: 1,396 default / 1,434 expanded passed, zero failures, 53 ignored (this scale test ran separately); 49 acceptance checks; strict default/no-default/union Clippy, native release, offline WASM and six Node checks, CLI smoke, 80 fixed + 82 adaptive previous wire cases exactly byte-for-byte including fees/status. Remote CI for this new commit is separate.

From the repository root:

```sh
python validation/native-adaptive-guard-endpoint-event/handoff_oracle.py | cmp - validation/native-adaptive-guard-endpoint-event/reference.json
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_adaptive_guard_endpoint_event_public_v
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_mna_endpoint_event_resource_public
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --lib n4c2b_r_actual_consumed_cursor_failures_return_original
cargo test --release --locked --offline --test native_adaptive_guard_endpoint_event_scale_public_v -- --ignored --nocapture --test-threads=1
```

These direct Rust sampled-endpoint handoff tests do not establish
continuous roots, automatic adaptive restart, arbitrary switching,
resets or impulses, Event CLI, MATLAB/Simulink parity or unverified
scale/performance.

## 中文说明

N4c2b 将 N4c2a **真实保留的、宏步误差估计已核验的细步终点**，与 N4c1
既有直接同一时刻 Event 事务连接。调用者显式消费实际不透明终点定位游标，
提交原、右两个真实活跃驱动程序和猜测值。使用同一真实嵌套驱动授权、源/结构、
MNA 方程、求解器和物理审计，仅实际采样一次右程序；不另设求解器、谱系或伪造
接受状态。

接口为 quote_native_mna_adaptive_be_guard_endpoint_event_context_v1 /
create_native_mna_adaptive_be_guard_endpoint_event_context_v1，创建真实
组合授权。通过 permit.endpoint_mut() 执行已有 Initial、N4c2a begin/advance。
当真实状态 EndpointReady 时，把实际游标按值传给
accept_native_mna_adaptive_be_guard_endpoint_event_v1。成功返回真实 Event
状态、实际区间及完整 Event 回执；认证、下层、取消或发布失败则返回真实完整
原游标和错误。原滚动及待用中点/细步、真实计数、步长、区间和上限不变，已付
实际工作不假装不存在。

先认证原滚动状态、真实源/结构、原程序和权限，再验证完整待用关系。只有真实
第二段合格区间及实际相邻历史可进入 Event；第一段窄区间、细化清除的历史区间、
普通 N4b 公开区间均不可。真实细步是 N4c1 前一状态；实际待用中点与已有较老
状态在同一实际绑定中认证，原程序确实属于这些真实状态。右程序为新的真实驱动
代次并绑定同一结构，元数据认证无额外数值收费。右 PWL 仅在细步原始时间位实际
采样一次，不重采原程序，也不再运行一次定位器。

Event 保持真实 C 差分电压和真实 L 电流连续，复用严格 64-EPS 独立瞬时物理
审计。原始时刻为真实细步时刻，无 h/离散系数/区间能量；新谱系来自原共同授权，
前驱为真实细步而非原滚动 Initial 或中点。仅真实 Publish 成功后才释放原游标
真实滚动及待用 pin，返回唯一新 Event 状态。猜测 pin 仍由调用者持有，真正结果
若与该猜测共享 owner 则保持真实别名。不在发布后增加收费、取消检查或额外可失败
数值步骤。后续必须显式调用右程序严格未来真实 BE，然后可用真实 BE/Event 相邻
历史执行 BDF2；Event 作为 BDF2 最近历史在访问 h 前明确拒绝，不自动重启控制器。

独立精确算例：

1. 单节点 V/R/L，R=L=1，左 V(t)=1+8t，原 Initial [1,−2,1]。h=1/8 s、
   2 V 上升阈值；真实中点 [3/2,−83/32,35/32] @1/16 s、真实细步
   [2,−103/32,39/32] @1/8 s。新右 V=3 V 时真实 Event
   [3,−135/32,39/32] 仍在 **1/8 s**，电感39/32 A 连续；瞬时源功率
   405/32 W=电阻9 W+电感117/32 W，储能1521/2048 J，无区间能量。
   显式后续 BE@1/4 s [3,−147/32,51/32]，BDF2@3/8 s
   [3,−159/32,63/32]，均为真实正常时间方法。
2. 两节点 a/b：a 并联 V=1 V、C=1 F（初始差分1 V）、R=1 Ω；
   b 独立 R=1 Ω 和 I(g,b)=1+8t。真实左 Initial [1,1,−1,0]、
   中点 [1,1.5,−1,0]、细步 [1,2,−1,0]；只让 b 电压形成真实守卫跨越。
   右强制 a=2 V 与实际电容1 V 连续约束冲突，真实采样、求值后下层拒绝，
   完整原游标返回且未发布新谱系。换不同真实右驱动 V(a)=1 V、I(g,b)=2 A
   后实际 Event [1,2,−1,0] 成功：0.5 J 电容储能、5 W 瞬时源与电阻功率、
   电容吸收0 W、无区间能量。
3. 真实第一段未合格或细化清除的游标即使保留历史区间也不可接续 Event，认证后
   明确拒绝；错误原程序先认证，无额外实际数值收费。

专用资源角色计入整体真实原游标、真实附加中点绑定、借用猜测、有界结果槽与
最终所有权交付。接续本身无额外工作费，实际等于既有 N4c1 直接 Event
（独立资源测试实际逐项核对），包含唯一右采样、求值、纠正、物理审计和真实
Publish。验证覆盖真实发布工作预算少一单位、元数据少一字节、所有权与结果别名、
错误输入、实际十类付费边界取消；失败不丢原游标、不虚构新接受谱系。三个数值组、
三个资源组与私有付费边界测试在本地 Debug、O3 正常栈通过，公共数值及资源组 O3 1 MiB 直跑通过。独立后置规模验证真实十万连通节点、404,054器件、15万未知量，三次 BE 与一次 Event 实际校正，所有坐标与所有权核对，源/电阻2,921,440 W，电容25,000 J不变；Debug、O3和O3 1 MiB直跑通过。完整本地默认1396、扩展1434项零失败、53忽略（本规模单独实跑），49验收、三套Clippy、离线WASM与6项Node、CLI及80固定+82自适应旧输出逐字节（含收费及状态）通过。远端CI另验。复验命令见英文部分。

本阶段不宣称连续根、自动切换、自动重新启动控制器、任意拓扑事件、储能重置、
冲量、命令行 Event、MATLAB/Simulink 对等或未经验证的规模与性能。
