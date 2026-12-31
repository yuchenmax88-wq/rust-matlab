# Native immutable declared transition roster (N4d2)

[English](#interface) · [简体中文](#中文说明) ·
[Single two-commit transition (N4d1)](NV-NATIVE-MNA-ADAPTIVE-GUARD-TRANSITION.md) ·
[Actual endpoint Event handoff (N4c2b)](NV-NATIVE-MNA-ADAPTIVE-GUARD-ENDPOINT-EVENT.md)

**Evidence status:** N4d2 actual independent verification passed seven numerical, four public resource and two private resource groups (real bind/select cancellation and pre-/post-Event retry) on normal-stack Debug and O3. All eleven public groups passed direct O3 1 MiB. A separate post-code scale test actually scanned 100,000 immutable caller-owned plan rows, charging 64 bind + 6,400,000 row work credits with 100,000 actions and 1,563 refills, no new numerical owner/pin/payload, and executed the first genuine selected transition. It also refused an actual adjacent duplicate at row 99,999 after the authentic paid scan. Debug, O3 and O3 1 MiB all passed. This is not 100,000 simulated transitions or network size. Full local gates: 1,428 default / 1,466 expanded passed, zero failures, 54 ignored; 49 acceptance checks, three strict Clippy configurations, native release, offline WASM and six Node checks, CLI smoke and 80 fixed + 82 adaptive previous wire cases byte-identical including fees/status. Remote CI is separate.

N4d2 offers an immutable caller-declared sequence of finite transitions on
one existing native driven MNA engine. A caller binds borrowed rows,
starts an actual endpoint-localizer cursor and then requests one explicit
action at a time. The runner does not invent a new solver or event,
execute an entire schedule in one call, or silently continue past a
guard. Each selected transition preserves the real N4d1 Event/Begin
commit distinction.

## Interface

Import `ruat::resource_context_v1::ledger_v1::*`. Its native experimental
feature is `runtime-scalable-value-experimental`.

- `quote_native_mna_adaptive_be_guard_transition_roster_context_v1(request, slots)`
  and `create_native_mna_adaptive_be_guard_transition_roster_context_v1(request, slots, cancel)`
  quote/create the single actual combined context and
  `NativeMnaAdaptiveBeGuardTransitionRosterPermitV1`. The latter provides
  `transition_mut()`, the existing N4d1 authority. Through it, the caller
  constructs the genuine initial state and begins the endpoint localizer;
  no detached second trajectory or numerical authority is introduced.
- `NativeMnaAdaptiveBeGuardTransitionRosterRowV1<'a,'j>` contains
  `right_program: &'a NativeMnaDriveProgramV1<'a,'j>` plus the existing
  `NativeMnaAdaptiveBeGuardTransitionPlanV1`. The real program pins are
  already authenticated numerical owners. Each row's plan specifies the
  Event correction policies and the policy/guard/localization settings
  for the following fresh segment.
- `job.bind_native_mna_adaptive_be_guard_transition_roster_v1(&permit, &structure, &initial_program, &rows, &cancel)`
  authenticates actual initial and right-side programs from the same
  job/structure/source generations, and returns an opaque immutable
  `NativeMnaAdaptiveBeGuardTransitionRosterV1` and bind receipt.
  Adjacent actual drive-owner identities must differ, including initial
  versus row 0. Equal numerical values in distinct actual program
  generations are allowed; nonadjacent reuse is allowed. A malformed
  future numerical policy is not eagerly executed or prevalidated here:
  if its Event succeeds and fresh Begin fails, that genuine partial
  success must remain visible.
- `job.begin_native_mna_adaptive_be_guard_transition_roster_v1(&permit, &roster, cursor, &cancel)`
  consumes an actual endpoint cursor under the initial live program.
  It performs metadata authentication only, starts at ordinal 0 and
  returns the original whole cursor on error. Empty rosters are valid.
- `job.step_native_mna_adaptive_be_guard_transition_roster_v1(&mut permit, runner, guess, &cancel)`
  consumes the current runner and returns it plus a step receipt, or the
  actual returned runner plus typed step error. `guess` is
  `Option<&PinnedF64V1>`: only EndpointReady requires `Some`, all other
  states require `None`. A caller may not overwrite the contained
  numerical state, ordinal, roster row or pending plan.
- The runner exposes read-only `next_ordinal()`, `status()`,
  `roster_descriptor()`, `segment_cursor()`, `pending_restart()` and
  `active_program()`. The consuming `into_parts()` returns the actual
  ordinal and owned phase: Segment { cursor } or RestartPending { pending }.
  This is the explicit escape/final-state handoff, not a new state
  constructor. The pending state retains the real Event and its evidence;
  the existing N4d1 `into_event()` can explicitly abandon the saved
  restart while returning the actual Event token, receipt and plan.

Schematic Rust workflow, after binding authentic programs and producing
a true initial cursor under this permit:

```rust
use ruat::resource_context_v1::ledger_v1::*;

let rows = [
    NativeMnaAdaptiveBeGuardTransitionRosterRowV1 {
        right_program: &right_1,
        plan: plan_1,
    },
    NativeMnaAdaptiveBeGuardTransitionRosterRowV1 {
        right_program: &right_2,
        plan: plan_2,
    },
];

let (roster, bind_receipt) =
    job.bind_native_mna_adaptive_be_guard_transition_roster_v1(
        &permit, &structure, &initial_program, &rows, &cancel,
    )?;

let runner = job.begin_native_mna_adaptive_be_guard_transition_roster_v1(
    &permit, &roster, initial_cursor, &cancel,
);

// After handling begin's typed result, inspect the returned runner.
// For SegmentReady: make one explicit step with None.
// For EndpointReady: prepare a genuine pinned Event guess, step with Some(&guess).
// For RestartPending: retry only the saved fresh Begin with None.
// For Complete/Stopped: consume into_parts() or perform an authenticated terminal repeat.
```

The snippet illustrates the calling sequence; authentic model/program,
policy, guess and error handling are supplied by the application. The
[independent V fixture](../tests/native_adaptive_guard_roster_public_v.rs)
specifies complete constructions and expected values.

## One action and actual ownership

| Runner status | Explicit step effect | Roster selection fee |
|---|---|---:|
| SegmentReady | One actual endpoint-localizer advance. May become EndpointReady, but no Event in this step. | 0 |
| EndpointReady | One actual selected-row N4d1 Event then fresh Begin attempt. | 64 |
| RestartPending | One actual retry of the saved fresh Begin using the retained live right program. | 0 |
| Complete | Authenticate actual state, return unchanged runner and Terminal; no new segment advance. | 0 |
| Stopped(actual endpoint status) | Authenticate actual state, return unchanged runner and Terminal; no event inferred. | 0 |

The ordinal identifies the next authored transition row; it is not the
numerical step number or accepted-state lineage. Successful selection
alone does not advance it. The two real commits are distinct:

1. Before Event publication, a selection/authority/cancellation failure
   retains the exact old cursor. If actual Event fails, the old cursor
   is returned by N4d1. A later explicit attempt genuinely selects the
   same authored row again and pays 64 again.
2. After Event publication, a failed/cancelled Begin yields the opaque
   RestartPending. Its accepted Event, completed Event receipt, immutable
   plan and selected right-program identity are genuine. The ordinal
   remains unchanged; retry never reselects a row or repeats Event.
3. Only actual successful fresh Begin installs the returned cursor under
   the right program and increments ordinal once. The returned step
   receipt contains actual old/new ordinal, status, optional selection
   receipt and actual Segment/Transition/Restart/Terminal outcome.

A roster becomes Complete when all its declared transitions have
successfully begun their next segment. **Complete does not mean the final
segment has already been simulated to its end.** The caller can consume
the final real fresh cursor and explicitly continue the existing
endpoint-localizer API. If a segment stops or ends without reaching a
required transition, Stopped keeps the actual lower terminal status,
without selecting the remaining roster rows.

## Resource and numerical semantics

The roster holds the actual borrowed immutable slice of authored rows,
not an engine-owned vector of copied programs or a cloned numerical
state for each transition. The bind descriptor reports the checked
actual row count and borrowed inline bytes. Those caller-owned bytes are
not presented as measured RSS or a new ledger resident owner. Numerical
pins remain under the existing ledger. The dedicated metadata quote
accounts for bounded live wrapper/phase/copy roles and the existing
actual controller/transition scopes. There is no arbitrary roster
entry count cap; representability and the actual work/memory policy
remain relevant.

| Operation | Actual additional roster work |
|---|---:|
| Bind metadata | 64 |
| Bind scan | 64 per ordered row, one exact-ceiling WorkPrepay pool |
| Empty roster | Metadata 64, no scan |
| Begin roster / authenticated terminal repeat | 0 |
| Select during EndpointReady | 64 |
| Segment advance / pending retry | 0 additional roster fee |

Existing lower work remains charged exactly: real localizer advance,
real Event handoff, and real fresh Begin (the latter's existing
64 + 64 + 128 = 256 pools). No uncharged duplicate solver or hidden
right sample is introduced. The ordered scan authorizes each row before
reading it, authenticates its live program, and releases its admission
guard before the next paid action. The bind error contains the true
completed metadata, active scan receipt and successful row prefix;
paid credits are not refunded or confused with successful rows.
Selection failure returns the old phase and reports actual paid
prefix, including cancellation before/after action/data/seal.

Independent rational references (frozen before execution and checked by actual N4d2 tests),
for the simple V/R/L case, with state coordinates in native
`[node voltage, source current, inductor current]` order:

| Real phase | Time | Expected state |
|---|---:|---|
| First retained fine (left) | 1/8 | [2, -103/32, 39/32] |
| Row 0 right Event | 1/8 | [3, -135/32, 39/32] |
| Following actual midpoint | 3/16 | [3, -141/32, 45/32] |
| Following actual fine | 1/4 | [3, -147/32, 51/32] |
| Row 1 right Event | 1/4 | [4, -179/32, 51/32] |
| Following actual midpoint | 5/16 | [4, -187/32, 59/32] |
| Following actual fine | 3/8 | [4, -195/32, 67/32] |
| Optional row 2 right Event | 3/8 | [5, -227/32, 67/32] |

The same-time Event preserves the genuine inductor current. Row 1
expected storage is 2601/2048 J and instantaneous source power is
179/8 W (= 16 + 51/8); row 2 storage 4489/2048 J, power 1135/32 W
(= 25 + 335/32). These are discrete checked actual endpoint references,
not a continuous-time root or an inferred physical impulse.

Reproduction entry points:

```sh
cargo test --locked --offline --features runtime-scalable-value-experimental --test native_adaptive_guard_roster_public_v
cargo test --locked --offline --features runtime-scalable-value-experimental --test native_mna_roster_resource_public
cargo test --locked --offline --features runtime-scalable-value-experimental --lib n4d2_roster
python3 -B validation/native-adaptive-guard-roster/roster_oracle.py | cmp - validation/native-adaptive-guard-roster/reference.json
cargo test --release --locked --offline --test native_mna_roster_scale_public_r -- --nocapture --test-threads=1
```

Scope: native Rust API, explicit finite authored rows, existing driven
BE, genuine discrete fine endpoint localization and existing same-time
Event continuity. No automatic arbitrary guard mapping, continuous root,
state reset, topology/impulse, cross-Event BDF2 continuity, new file/CLI
wire protocol, full simulation compatibility or unmeasured performance
advantage is claimed.

## 中文说明

N4d2 在上一阶段的真实 Event → 新段 Begin 基础上增加**原生有限切换序列**。
用户事先提供不可变借用的右侧驱动程序和切换策略数组，每次只请求执行一个
实际动作。它不是第二套求解器，也不会自动跑完整个序列。

### 使用接口

- `quote_native_mna_adaptive_be_guard_transition_roster_context_v1` /
  `create_native_mna_adaptive_be_guard_transition_roster_context_v1`：
  申请独立的序列元数据预算，但仍使用同一实际上下文和原有驱动物理求解权限。
  通过返回的 `permit.transition_mut()` 访问原有 N4d1 权限。
- 每个 `NativeMnaAdaptiveBeGuardTransitionRosterRowV1` 由
  `right_program`（实际已绑定驱动程序借用）和 `plan`（已有 Event
  求解策略、新段步长/容差/守卫/定位策略）组成。
- `bind_native_mna_adaptive_be_guard_transition_roster_v1`：
  同一作业、源和结构下逐行认证真实驱动程序；相邻的真实驱动所有者身份必须不同，
  但相同数值、不同真实代次可以使用，不相邻的程序允许再次使用。
- `begin_native_mna_adaptive_be_guard_transition_roster_v1`：
  消耗现有实际端点定位游标，从序号 0 开始，只做元数据认证，不进行仿真。
  失败返回完整原游标；空数组合法。
- `step_native_mna_adaptive_be_guard_transition_roster_v1`：
  消耗并返回真实序列游标，成功有真实收据，失败有真实错误与所有权。
  仅 EndpointReady 接收调用者实际借用的 Event 初猜 `Some(&guess)`；
  其他状态传 `None`。
- 只读接口包括 `next_ordinal()`、`status()`、`roster_descriptor()`、
  `segment_cursor()`、`pending_restart()` 和 `active_program()`。
  `into_parts()` 可显式取出当前真实序号和真实游标或待重启状态。

### 状态与两次真实提交

| 状态 | 这一次 step 做什么 | 额外序列选择费用 |
|---|---|---:|
| SegmentReady | 原有端点定位器实际推进一次，即使产生 EndpointReady 本次也不切换 | 0 |
| EndpointReady | 选择当前一行，执行真实 Event 与新段 Begin | 64 |
| RestartPending | 仅重试已保存的真实新段 Begin | 0 |
| Complete | 认证真实状态，不执行新段推进 | 0 |
| Stopped | 认证并保留底层停止状态，不推测事件 | 0 |

序号只代表下一条声明的切换行，不代表积分步数或数值状态谱系。
选择成功不增加序号。Event 未发布而失败时，原始完整游标仍保留，
下次显式尝试会重新选择并真实支付 64。Event 已实际发布、但 Begin
失败或被取消时，进入 RestartPending：保留真实 Event、完整 Event
收据、不可变计划及真实右侧程序身份，不伪造原始游标或跨 Event 回滚。
这时序号不增加。重试只执行 Begin，不重新读序列、不重新取样、
不重复 Event。仅新段真实成功创建才增加序号一次。

**Complete 仅表示声明的切换都已真实完成，且最终新段已经开始，
并不表示最终段已经仿真完毕。** 取出真实游标可继续显式推进。
若前一段未达到要求的守卫就停止，状态为 Stopped，剩余行不被提前读取。

### 资源与参考值

整个行数组由调用者拥有，内核持有不可变借用，不复制整份计划、
数值数组或程序所有者；描述符报告实际行数及借用行内字节数，
这不是 RSS 测量，也不是新数值所有者的显存/内存费用。
引用、单行、状态分支、收据和已有求解内核角色由专用元数据预算覆盖。
不另设固定行数上限，仍受整数可表示范围和真实计算资源预算限制。

绑定元数据费用 64，每行按真实有序读取认证收取 64，空序列只有元数据
64。只有 EndpointReady 真实选行额外支付 64，普通推进、待重启重试、
Begin 绑定序列和终止重复认证均不增加序列费用。底层真实求解、Event
和 Begin 仍正常计费（新段 Begin 现有费用 256）。取消和失败报告实际
已支付前缀及成功认证行数，不能把已预付工作误认为已经执行成功。

上方表格是独立事前有理数参考：在同一 V/R/L 模型中依次切换 V=3、
V=4、V=5；同一物理时刻真实 Event 分别保持电感电流 39/32、51/32、
67/32 A。第二、第三次切换预期储能分别为 2601/2048、4489/2048 J，
瞬时功率分别为179/8、1135/32 W。这些独立事前有理数参考已由真实测试核对，不是连续根定位或冲量结论。

实际验收：7数值组、4公共资源组、2私有资源组在正常栈Debug/O3通过；11公共组O3 1 MiB直跑通过。真实十万条调用者拥有的借用计划行绑定扫描，费用64+6,400,000、实读100,000行、1563次重填，无新增数值owner/pin/payload；完成首个真实切换，并真实拒绝末尾第99,999行相邻重复。规模测试Debug/O3/1MiB通过，非十万次仿真切换或物理网络规模。默认1428、扩展1466项测试零失败、54忽略；49验收、三套Clippy、离线WASM与6项Node、CLI、80固定+82自适应旧记录逐字节（含收费/状态）通过。远端CI另验。

本阶段只提供原生 Rust 声明式有限切换序列，使用已经存在的统一
物理求解与同一时刻 Event 连续性。没有新增任意自动事件映射、连续根、
状态重置、拓扑变化、冲量、跨 Event BDF2 历史、CLI/文件交换协议，
也不宣称 MATLAB/Simulink 全面兼容或未经实测的速度优势。
