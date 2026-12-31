# Native editable event-plan carrier and scoped service (N4d3a)

[English](#editable-file) · [简体中文](#中文说明) ·
[Native transition roster (N4d2)](NV-NATIVE-MNA-ADAPTIVE-GUARD-ROSTER.md) ·
[Two actual commits (N4d1)](NV-NATIVE-MNA-ADAPTIVE-GUARD-TRANSITION.md)

**Verified local cloud gate (2027-01-01):** independent V7, public R5
and private R5 passed on standard Debug and optimized builds. Both public
suites also passed direct optimized execution with a 1 MiB test-thread
stack. The rational references below were frozen before implementation
and checked against real file-driven states, powers and receipts.
The real 100,000-row editable-file fixture was streamed into the host and
authenticated; it executed the first genuine Event and fresh Begin,
rather than pretending to run 100,000 switching events. The actual
over-reserve and one-byte-short refusal test confirmed drop-before-release
and complete owner/pin/job cleanup.

NVMNATEXT3 is a human-editable, finite declared switching plan for the
existing native MNA engine. N4d3a parses a real file, binds two real
V/I drive program generations, authenticates an actual roster, accepts
a real Initial state, begins the actual endpoint-localizer segment and
makes the live runner available within a scoped Rust consumer. N4d3a did **not** expose a new CLI or wire schema; the subsequent
[N4d3b command and schema5](NV-NATIVE-PHYSICS-EVENT-PLAN-CLI.md)
now connect this exact service to bounded output.

## Executed validation and engine architecture

The file service and the public N4d2 consuming API now call the **same
single roster-step core** with the actual runner slot. Ready advances a
borrowed real cursor; Event and restart move that actual cursor only
for their respective existing transactions. The public owning result is
constructed after the lower execution returns. The host constructs its
own receipt only after the nested scopes unwind, using the actual snapshot
captured while file data, scratch, and session were alive. This is a stack
and ownership simplification, not a second solver, a new audit threshold,
or an enlarged test stack.

The 100,000-row test checks the actual file length, each real authored
row, 6,400,000 roster scan work credits and 1,563 scan refills, the
first genuine selection and same-time transition, and no numeric owner
allocated for the borrowed rows. The row count is a plan-ingress bound
demonstration, not a physical network size or a throughput comparison.

- Default **1,445 passed**, expanded **1,483 passed**; zero failures,
  54 ignored (separate scale probes run explicitly).
- Previous N4d2 V7/R4/100,000-row scale and private R2 passed Debug
  and optimized, all three public suites passed 1 MiB direct execution.
- 49 acceptance checks; strict formatting/Clippy in default, no-default
  and expanded configurations; native release, offline WASM and six Node
  checks; 80 fixed and 82 adaptive historical CLI records byte-identical,
  including fees and status.
- Native release SHA-256: `0af1b9381a03916d35b4eb2390ea8e5cd85a717261abc1c0bf9d2c00ef97cfa7`.
- The parent N4d2 [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53021627772)
  succeeded on Ubuntu and Windows; its expanded CI was cancelled.
  New remote CI is reported separately after publication.

## Editable file

The header's eight counts are:

```
NVMNATEXT3 nodes devices parameters driven left_knots right_knots guesses transitions
```

The first three sections use the existing NVMNATEXT2 topology,
parameter and driven-record grammar, with the same device kinds,
number syntax, units, zero-based ordinals and ground spelling.
Subsequent sections are:

| Section | Content |
|---|---|
| `[left-knots]` | left_knots time quantities |
| `[left-amplitudes]` | driven × left_knots quantities, knot-major, driven ordinal order |
| `[right-knots]` | right_knots time quantities |
| `[right-amplitudes]` | driven × right_knots quantities, same driven order |
| `[initial-guess]` | guesses quantities, first nodes V, then branch-current A |
| `[event-guess]` | same shape, explicitly authored reusable Event guess |
| `[initial-segment]` | initial_time s followed by SEGMENT |
| `[transitions]` | exactly transitions rows, each: ordinal L-or-R SEGMENT |
| `[end]` | actual end marker, then only whitespace/comments and true EOF |

SEGMENT is a **fixed ordered** declaration; whitespace and line breaks
are interchangeable:

```
minimum_h s initial_h s maximum_h s end_time s
absolute_v V absolute_a A relative 1
max_total_attempts max_consecutive_rejections
guard_index V-or-A rising-or-falling threshold guard_unit
time_tolerance s max_localization_attempts
```

The guard kind is literally V or A; the direction is literally rising
or falling. The following threshold is a quantity of that same kind.
The final time tolerance is a discrete localization width tolerance,
not a continuous root tolerance. No field is implicit.

L is the initial drive program. The two sides share one real compiled
structure and one driven ordinal owner, but each has its own genuine
knot/table owners. Every transition row explicitly selects L or R.
Adjacent generations must differ, including initial L and the first
row. Same-valued data in distinct real generations is valid; returning
to a previously used nonadjacent generation is valid. This carrier
version deliberately authors two drive generations, not arbitrary
program counts. There is no fixed row-count ceiling; actual budget and
representability checks apply. Both guesses are distinct actual pins,
and every Event attempt uses the one explicitly authored Event guess,
not a guessed endpoint copy.

Finite decimals, scientific notation, ordinary SI atom prefixes,
ASCII whitespace and # comments use the existing bounded text
parser. Unsupported/missing markers, malformed numbers, wrong units,
counts, duplicate adjacent drive identity and genuine lower failures
are refused with typed stage and cause. A lexically valid bad future
restart policy is not pre-executed during parsing: the actual Event
may publish first and actual Begin can then fail.

### Complete authored two-event example

This is the independently authored four-node example in
[fixtures/two_events.txt](../validation/native-text-event-plan-v/fixtures/two_events.txt).
It has four current sources, four ground resistors, two tie
resistors and two non-ground capacitors; neither the device state nor
the solver is reset at a declared Event.

```text
NVMNATEXT3 4 12 14 4 2 2 6 2
[topology]
I gnd 0
I gnd 1
I gnd 2
I gnd 3
R 0 gnd
R 1 gnd
R 2 gnd
R 3 gnd
R 0 2
R 1 3
C 0 1
C 2 3
[parameters]
0 99 A
1 99 A
2 99 A
3 99 A
4 1 ohm
5 1 ohm
6 1 ohm
7 1 ohm
8 1 ohm
9 1 ohm
10 1 F 1 V
11 1 F 1 V
[driven]
0 1 2 3
[left-knots]
0 s 0.5 s
[left-amplitudes]
2 A 1 A 2 A 1 A
6 A 5 A 6 A 5 A
[right-knots]
0 s 0.5 s
[right-amplitudes]
3 A 2 A 3 A 2 A
7 A 6 A 7 A 6 A
[initial-guess]
2 V 1 V 2 V 1 V 0 A 0 A
[event-guess]
4 V 3 V 4 V 3 V 0 A 0 A
[initial-segment]
0 s 0.03125 s 0.125 s 0.125 s 0.5 s
0.001 V 0.001 A 0 1 4 4 1 V rising 2 V 0.0625 s 0
[transitions]
0 R 0.03125 s 0.125 s 0.125 s 0.5 s
0.001 V 0.001 A 0 1 4 4 1 V rising 4 V 0.0625 s 0
1 L 0.03125 s 0.125 s 0.125 s 0.5 s
0.001 V 0.001 A 0 1 4 4 1 V rising 5 V 0.0625 s 0
[end]
```

The first guard is coordinate 1 rising through 2 V. Each row selects
a true right-side program and declares the next segment's policy and
guard. The second guard is coordinate 1 rising through 4 V. The final
row declares a fresh segment with a 5 V guard; completing the declared
roster does not simulate that final segment.

Independent exact rational references, from
[reference.json](../validation/native-text-event-plan-v/reference.json),
not yet actual N4d3a results:

| Time (s) | Side / actual phase | Expected native coordinates | Source & resistor W |
|---:|---|---|---:|
| 0 | L Initial | [2,1,2,1,0,0] | 10 |
| 1/16 | L midpoint | [5/2,3/2,5/2,3/2,0,0] | 17 |
| 1/8 | L fine | [3,2,3,2,0,0] | 26 |
| 1/8 | R Event | [4,3,4,3,0,0] | 50 |
| 3/16 | R midpoint | [9/2,7/2,9/2,7/2,0,0] | 65 |
| 1/4 | R fine | [5,4,5,4,0,0] | 82 |
| 1/4 | L Event | [4,3,4,3,0,0] | 50 |

Both capacitors retain 1 V differential; total expected stored energy
is 1 J, capacitor absorbed power zero. Each Event is a same-time
continuity solve and instant power audit, not an interval energy
integration, reset or impulse. The same explicitly supplied Event
guess is used for both real transitions.

## Scoped native Rust interface

Use the existing native experimental feature
`runtime-scalable-value-experimental` and import
`ruat::resource_context_v1::ledger_v1::*`.

- `NativePhysicsTextEventPlanOptionsV1 { limits, slots, input_bytes }`
  specifies one real job, one worker, zero disk budget and the explicit
  input cap. The metadata quote is
  `quote_native_physics_text_event_plan_context_v1(options)`.
- Implement `NativePhysicsTextEventPlanConsumerV1` with its single
  `consume(&mut self, session: &mut NativePhysicsTextEventPlanSessionV1<'_, '_, '_, '_, '_>) -> Result<(), NativePhysicsTextEventPlanConsumerStopV1>`.
- `run_native_physics_text_event_plan_v1(path, options, &mut consumer, &cancel)`
  returns the actual file evidence, Initial receipt, local Begin
  receipt, final real runner summary and job snapshot; or typed
  `NativePhysicsTextEventPlanRunErrorV1` with only actually completed
  milestones. The callback receives the live scoped session; no
  reference to file-owned program/row/pins outlives the service.
- Read-only session access:
  `evidence()`, `roster()`, `runner()`, `event_guess()`,
  `job_snapshot()`. The actual current and pending pair/Event values
  are inspectable while the real owners remain live.
- `session.step()` performs exactly one actual N4d2 roster action.
  It uses the authored Event guess only for EndpointReady, and no
  guess for other states. It restores the actual consuming runner on
  success and failure; error is borrowed from the real last step-error
  slot. There is no automatic retry or second solver.

Schematic consumer (options/model file supplied by caller):

```rust
use ruat::resource_context_v1::ledger_v1::*;
use std::{path::Path, sync::atomic::AtomicBool};

struct ExplicitConsumer;
impl NativePhysicsTextEventPlanConsumerV1 for ExplicitConsumer {
    fn consume(
        &mut self,
        session: &mut NativePhysicsTextEventPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), NativePhysicsTextEventPlanConsumerStopV1> {
        use NativeMnaAdaptiveBeGuardTransitionRosterStatusV1::*;
        loop {
            match session.runner().status() {
                SegmentReady | EndpointReady => {
                    // This explicit request is exactly one actual action.
                    // On error stop, do not automatically retry Event/Begin.
                    let receipt = session.step()
                        .map_err(|_| NativePhysicsTextEventPlanConsumerStopV1)?;
                    // Application can inspect the actual receipt here.
                    let _ = receipt;
                }
                RestartPending | Stopped(_) => {
                    // Consumer chooses to stop and preserve actual evidence.
                    return Err(NativePhysicsTextEventPlanConsumerStopV1);
                }
                Complete => return Ok(()),
            }
        }
    }
}

// With a real ResourceLimitsV1 and LedgerSlotsV1:
let mut consumer = ExplicitConsumer;
let cancel = AtomicBool::new(false);
let result = run_native_physics_text_event_plan_v1(
    Path::new("two_events.txt"), options, &mut consumer, &cancel,
);
```

The loop is an explicit application decision, NOT hidden service
iteration. An application may inspect and deliberately retry only an
actual pending Begin by explicitly stepping again; the previous Event
is not republished. Consumer success need not mean Complete (a visitor
may inspect without advancing). The actual summary/status/ordinal is
authoritative. Completion means all declared transitions completed
actual fresh Begin; it does not mean final-segment end was reached.

## Failure, ownership and resource evidence

The consumer is called only after genuine regular-file open and
same-handle extent, actual EOF/growth/truncation checks, actual source
and structure authentication, both live program bindings, the
complete true roster binding, accepted Initial and both actual
localizer/roster Begin, plus the final actual cancellation check.
No consumer effects or numerical state are pretended on ingress
refusal. If Initial commits but Begin fails, the completed Initial
receipt remains actual evidence; dropping the live state at service
cleanup is not a physical rollback.

The file parser retains bounded tokens, not an entire text file.
Actual numeric arrays are allocated directly into existing ledger
owners. The authored typed row array contains only real borrows plus
plans. It is admitted as actual scoped host scratch (no numeric owner
or pin minted for rows), its returned allocation capacity is inspected,
and that true pending byte count remains charged while borrowed by the
roster/session. Empty rows allocate no scratch. On every normal or
failure exit the row Vec is destroyed before the scratch reservation
is released, after every real borrower has gone out of scope.

| New file work | Tariff |
|---|---:|
| Header magic + eight counts | 32 + 8×32 |
| Quantity pair (number and unit) | 512 |
| SEGMENT | 4800 |
| Initial-segment marker + time + SEGMENT | 32 + 512 + 4800 |
| Transitions marker | 32 |
| Each row ordinal, selector, SEGMENT, actual push | 4865 |
| End marker + actual EOF check | 32 + 1 |

All existing physical token/scalar/owner fees remain unchanged; actual
refill costs twice the actual bytes and charges actual ingress payload.
The genuine N4d2 roster bind charges 64 metadata plus 64 per scanned row;
the actual Initial, Begin and each subsequent step retain their
existing lower fees. No response payload, CLI writer, or output
emitted-prefix promise is added by N4d3a. Scratch admission is a
prospective work floor, not duplicate work payment.

If a selected Event fails, actual original endpoint state remains; if
Event publishes and fresh Begin fails, the actual pending Event and
completed Event receipt are retained in the real runner. Consumer
failure reports the actual status, ordinal, phase descriptors, snapshot
and actual last step error where present. A consumer returning Ok with
an outstanding actual step error is still a typed Consumer failure.
External consumer effects are not refunded or rolled back. A valid
file with zero rows produces real Initial and Begin, then an actual
Complete roster with zero transitions.

Reproduction entry points (actual gate outcomes reported separately):

```sh
cargo test --locked --offline --features runtime-scalable-value-experimental --test native_physics_text_event_plan_public_v
cargo test --locked --offline --features runtime-scalable-value-experimental --test native_physics_text_event_plan_resource_public_r
cargo test --locked --offline --features runtime-scalable-value-experimental --lib n4d3a_text_event_plan
python3 validation/native-text-event-plan-v/make_oracle.py
```

## 中文说明

NVMNATEXT3 是统一物理内核的**可编辑事件切换工程文件**。N4d3a 把真实
用户文本、双驱动程序、守卫和切换策略接到已经存在的真实 N4d2 序列，
提供原生 Rust 作用域内的消费者服务。不是另一套求解器，也不自动跑完
文件。N4d3a 阶段没有新增命令行；后续 [N4d3b 命令行与 schema5](NV-NATIVE-PHYSICS-EVENT-PLAN-CLI.md#简体中文) 已接入同一文件服务。

### 实测验收

真实十万条文本计划逐行解析、绑定、校验，执行首个实际 Event 与 Begin，
不是十万次仿真；扫描消耗 640 万工作额度、1,563 次补充，计划行没有新增
数值所有者。真实分配器超额容量、差一字节的居民内存拒绝、取消和先销毁
向量再释放预约均通过。原 N4d2 公共入口与文件服务共用单个真实序列步进核心，
不重复求解、不放宽物理容差，也不通过提高测试栈掩盖栈问题。
数值7项、公有资源5项、私有资源5项通过标准 Debug/O3，
两组公有测试直接1MiB运行通过；默认1,445、扩展1,483项零失败，
49项验收、三种严格Clippy、离线WASM/Node和162组历史记录逐字节通过。
旧 N4d2 独立数值、资源与规模回归也通过。该阶段是文件服务，不是命令行发布。

### 文件格式

文件头八个无符号计数依次为：节点、器件、参数、驱动记录、左侧节点时刻数、
右侧节点时刻数、初猜坐标数、切换行数。上面的完整四节点示例可直接编辑。
`[topology]`、`[parameters]`、`[driven]` 沿用原 NVMNATEXT2 语法、
SI 单位和实际器件记录序号。

- `[left-knots]`、`[left-amplitudes]` 为实际左驱动 L；
  `[right-knots]`、`[right-amplitudes]` 为实际右驱动 R。
  两侧共享真实编译结构和被驱动记录序号，但各自持有真实时刻和数据所有者。
- `[initial-guess]` 和 `[event-guess]` 是两个独立实际数值所有者，
  前节点坐标为 V、其余支路电流为 A。所有事件使用同一个明确编写的 Event
  初猜，不暗中复制真实端点作为初猜。
- `[initial-segment]` 先写起始时刻（s），再写完整 SEGMENT：
  最小/初始/最大步长、结束时刻、V/A 绝对容差、相对容差（1）、最大尝试
  与连续拒绝次数、守卫坐标序号、V 或 A、rising 或 falling、相应单位阈值、
  定位时间容差（s）、定位尝试上限。
- `[transitions]` 每行依次写零基序号、L 或 R、下一段完整 SEGMENT。
  初始为 L；相邻真实驱动代次必须不同。不相邻可重复使用，数值相同但
  所有者代次不同可用。本格式只定义两个驱动代次，不是任意程序数量；
  行数不设任意固定上限，仍受真实资源准入和整数可表示范围约束。
- 最后写 `[end]`，实际文件末尾必须通过原有 EOF 检查。

### 使用与失败语义

`quote_native_physics_text_event_plan_context_v1` 申请实际资源预算，
`run_native_physics_text_event_plan_v1` 接受文件路径、预算、消费者与取消信号。
消费者只在真实 EOF、全部真实绑定、Initial 和 Begin 均完成后被调用一次。
在有效会话作用域内，使用 `runner()`、`roster()`、`evidence()`、
`event_guess()` 和 `job_snapshot()` 读取真实状态及证据。
每次 `session.step()` 恰好调用原本真实 N4d2 一次：
普通推进、EndpointReady 的已声明切换或 RestartPending 的 Begin 重试。
没有隐式重试、自动根搜索、拓扑变化或第二套数值计算。

若 Event 未成功发布，保留实际原游标；若 Event 已发布而新段 Begin 失败，
保留真实 Event、完整 Event 收据和相同切换序号，不虚构回滚。
消费者停止或最后一次实际 step 错误都会返回真实阶段、实际描述符、
作业快照和相应错误。消费者返回 Ok 也不等于完整仿真结束；
必须检查实际状态。Complete 只表示所有声明切换已经成功开始新段，
不表示最终新段仿真至结束时刻。

### 资源与参考值

内核不读整文件到字符串或无界数组，不复制真实数值状态。
原生数值直接进入原有受监管所有者；类型化切换行数组使用实际暂存容量
预算，保留借用期间的真实 pending bytes，不为行数组伪造数值所有者或
pin。释放时先销毁借用数组，再释放实际暂存预算；任何失败或取消同样如此。
空序列不分配行暂存。

每条 SEGMENT 实际文本解析费用 4800；行号、程序选择、SEGMENT、实际写入
一行合计4865，另有真实标记、文件读取和原有物理输入费用；
实际 N4d2 绑定为 64 + 64×行数。原 Initial、Begin、Event、推进等费用
照常计算，没有重复收费或重复数值求解。

上方独立事前有理数参考例在 1/8 s、1/4 s 完成 L→R→L 两次同一时刻
真实 Event，每次都保持两只电容的真实差分电压 1 V、总储能 1 J，
瞬时物理功率平衡参考分别见上表。**这些参考仍需实际独立门禁验证**，
并非已实测结论。此服务只描述已经建立的离散端点、同一时刻 Event 和
明确有限切换序列；不宣称连续根、冲量、状态重置、任意拓扑或
MATLAB/Simulink 全面兼容。
