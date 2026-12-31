# Explicit fresh guarded adaptive BE segment after an accepted Event (N4c2c)

[English](#existing-interface) · [简体中文](#中文说明) ·
[Direct driven Event](NV-NATIVE-MNA-DRIVEN-EVENT.md) ·
[Checked endpoint retention](NV-NATIVE-MNA-ADAPTIVE-GUARD-ENDPOINT.md) ·
[Consuming endpoint-to-Event handoff](NV-NATIVE-MNA-ADAPTIVE-GUARD-ENDPOINT-EVENT.md)

**Evidence status:** N4c2b published the genuine consuming endpoint-to-Event transaction. N4c2c independently verified fresh adaptive continuation via the existing public Rust API. Four numerical groups, four resource groups and one private resource group (15 real cancellation cuts) passed normal-stack Debug and optimized runs; all eight public groups also passed direct O3 1 MiB. The normal release byte hash and all four offline artifact hashes equal N4c2b; no production numerical path was modified. Full local gates: 1,405 default / 1,443 expanded passed, zero failures, 53 ignored; 49 acceptance checks; strict default/no-default/union Clippy, offline WASM and six Node checks, CLI smoke and 80 fixed + 82 adaptive old wire cases byte-identical with fees and status. Remote CI is separate.

The existing adaptive BE controller can begin from an authenticated
accepted state, including Event. Its actual start path accepts a genuine
Event's phase and history descriptor (h absent), then creates a fresh
segment with the caller's new policy and the right live drive program.
No synthesized Initial, duplicate solver, automatic restart, separate
lineage, interpolation of an earlier state or bytecode compatibility
feature is needed. This stage does not add a new resume method or change
its public signature, fees or metadata quote.

## Existing interface

The public Rust namespace is ruat::resource_context_v1::ledger_v1.

Use the actual existing N4c2b combined permit created by
create_native_mna_adaptive_be_guard_endpoint_event_context_v1 (with its
existing quote function), then borrow the same actual nested endpoint
permit through endpoint_mut(). The previous token argument is the true
accepted Event returned by successful N4c1/N4c2b same-time continuity
acceptance, under its actual right-side program. A consumed cursor from
the previous segment, old historical sampled bracket, pending object's
description, or fabricated Initial cannot replace that token.

The existing begin method:
begin_native_mna_adaptive_be_guard_endpoint_localizer_v1 takes the permit,
actual compiled structure, right live program, owned previous accepted
state, fresh adaptive BE controller policy, fresh state guard, fresh
localization policy and cancellation signal. It returns the real new
endpoint localizer cursor and original LocalizerBeginReceipt, or the
actual previous state token with existing typed LocalizerError. No Event
target-time is supplied. The actual Event is consumed only on success;
a failed begin returns it to the caller intact.

The existing advance method:
advance_native_mna_adaptive_be_guard_endpoint_localizer_v1 takes the same
actual permit, structure/program, mutable actual new cursor and cancellation
signal. Each advance attempts at most one genuine lower adaptive BE trial,
and uses the existing fine-only guarded endpoint retention behavior if the
fresh guard crosses.

Schematic Rust use after actual successful Event acceptance:

```rust
use ruat::resource_context_v1::ledger_v1::*;

// event is the genuine accepted Event token, not a reconstructed Initial.
// right_program is the program actually bound to it.
let (mut cursor, begin_receipt) =
    job.begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
        permit.endpoint_mut(), &structure, &right_program,
        event, fresh_adaptive_policy, fresh_guard,
        fresh_localization_policy, &cancel,
    )?;
let round = job.advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
    permit.endpoint_mut(), &structure, &right_program, &mut cursor, &cancel,
)?;
```

The schematic assumes an error-handling context preserving the original
accepted Event returned by a failed begin. Subsequent advances are the
caller's explicit choices, subject to actual status and policy.
The combined permit still exposes the same actual underlying driven
authority through endpoint_mut().adaptive_mut().driven_mut() for direct
strictly later BE or BDF2 under their existing phase rules.

## Real history and a fresh caller policy

The authentic Event carries its original raw time, same-time predecessor
lineage, actual owner, program/source/structure identity, method Event
and h=None. The existing shared authentication checks all of that before
any paid new-segment start. The right program must be the exact live
program belonging to that Event, not the old program or a different
program with equal numerical values.

Fresh start uses the actual token as current; older is None. It does
not require a previous elapsed step or invent one:

| Fresh cursor field | Expected from existing start |
| --- | --- |
| Current | Actual accepted Event token; original owner/time/step/lineage unchanged. |
| Older | None; previous segment history is not imported. |
| Controller counters | Zero; these count this fresh segment's actual attempts. |
| Next step h | Fresh positive initial_h, not Event's absent h. |
| Last rejected h | None. |
| Base and localizer status | Ready. |
| Guard/localizer policy | Newly specified valid actual policy. |
| Bracket/ceiling/retry cap/baseline | None. |
| Pending endpoint | None. |

The same actual driven permit's next_lineage is **not** reset. The new
segment starts at the raw Event time, not time zero. Fresh counters do
not reset accepted step index or global accepted lineage. End time must
be strictly later than the Event time and lie within the live right program's
authored extent. All ordinary checks for valid finite bounds, tolerances,
guard index/unit/threshold and attempt limits remain.

The genuine new adaptive trial uses Event as the actual previous pin.
It computes a strictly positive future interval and equal representable
half-steps; the actual coarse and midpoint BE steps both start from that
real Event; the fine BE starts from the real midpoint. The estimator
still compares actual coarse/fine with unchanged represented V/A
tolerance, and each real lower BE uses existing strict physical audit.
The Event's h is never interpreted as a step or BDF2 coefficient.
The actual coarse is a sibling, midpoint/fine are true adjacent history.
A true clear accepted macro moves the actual midpoint/fine into older/current
and normally releases the old Event pin (unless an independent alias is
still held). A true qualifying second-leg crossing instead retains its
actual midpoint/fine as a new separate pending pair and keeps Event as
the rolling current. A first-leg narrow crossing still requires a smaller
genuine re-solve; no stale crossing sign is imported from the prior segment.

Guard sample position zero can be the actual Event. Future sample
positions must be the actual BE states. Strict-left/inclusive-right
direction semantics are unchanged; simply being at a threshold at the
Event does not automatically establish a new crossing. The old consumed
segment's bracket is not reactivated.

Direct BDF2 with Event as immediate previous phase remains a typed
InvalidHistoryPhase before h access. After a genuine positive-time BE,
Event may serve as the older adjacent member of a true later BDF2
transaction under the same new program. N4c2c's fresh adaptive segment
uses actual BE trials only; it does not add BDF2 across a same-time jump
or an automatic rearm of the prior cursor.

## Independently calculated references and executed verification

The following independent rational references build on the real N4c2b
one-node V/R/L handoff. R=L=1. Original left Initial [1,−2,1], left
PWL V(t)=1+8t; authentic checked fine [2,−103/32,39/32] at t=1/8 s.
The already published N4c2b scenario actually accepts the distinct right
V=3 V Event [3,−135/32,39/32] at that same raw time with no interval
energy. The new references calculate only the expected future BE
states using the exact formula i_L,new = i_L,old + h×V_new and
i_V = −(V+i_L). State order [node voltage, V source branch current,
inductor current]. These references were calculated before execution and the actual tests independently checked them.

### Clear fresh segment

Fresh guard: rising inductor current threshold 3 A, which is not reached
before the new end. Fresh min h=1/64 s, initial/max h=1/8 s,
end=3/8 s, two total macro attempts permitted, positive existing
estimate tolerance. Real right V=3 program covers those times.

| Expected actual state | Time (s) | Exact rational reference |
| --- | ---: | --- |
| Accepted Event (new current) | 1/8 | [3,−135/32,39/32] |
| First macro actual midpoint | 3/16 | [3,−141/32,45/32] |
| First macro actual fine | 1/4 | [3,−147/32,51/32] |
| Second macro actual midpoint | 5/16 | [3,−153/32,57/32] |
| Second macro actual fine | 3/8 | [3,−159/32,63/32] |

The exact coarse and fine end values agree in each macro. Expected
first clear macro commits actual midpoint/fine; second true clear macro
commits its genuine adjacent pair, with final current t=3/8,
older t=5/16, two issued/completed/accepted, no rejection,
Finished and no bracket/pending. Actual numerical, physical owner/lineage and paid evidence, not only output values, passed independent checks.

### Fresh new second-leg crossing

Use another actual Event from the same verified handoff process, but a
fresh rising inductor-current guard at 3/2 A = 48/32 A. One macro
attempt h=1/8 s, width tolerance1/16 s, zero further localization
attempts. The real Event current is 39/32 A, expected actual midpoint
45/32 A at t=3/16, actual estimator-checked fine 51/32 A at t=1/4.
Thus the first expected crossing is genuine second-leg midpoint→fine,
with expected width1/16 s.

A qualifying fresh EndpointReady should retain the actual new midpoint
[3,−141/32,45/32] and actual fine [3,−147/32,51/32] in the opaque
pending pair, even at the last permitted attempt. The rolling current
remains the genuine actual Event, older=None; actual issued/completed
one, rolling accepted/rejected zero. The new bracket must refer to actual
new trial owner/lineage values, not the old consumed N4c2b bracket.
Only the new actual qualifying pair may be retained; no automatic fresh
Event follows.

### Invalid fresh start and retry

An incorrect live old program, wrong context/job/permit, or cancelled
authentication must return the actual accepted right Event token unchanged
and spend no new numerical work. Invalid fresh localization width,
guard coordinate/unit/threshold, time bounds/extent, or cancellation
during actual paid start must return the original Event and actual typed
error/paid prefix. A valid retry still uses that real token and the same
permit lineage. No copied future state or fake Initial is created.

## Exact existing fees and resource verification

Successful fresh begin uses the original independent sealed actions:

| Actual action | Work credits |
| --- | ---: |
| LocalizerValidate | 64 |
| GuardValidate | 64 |
| Start | 128 |
| **Total** | **256** |

Actual context/job/source/program/previous-token authentication is
metadata-only and has no numerical work fee. The Begin receipt
contains the actual sealed validation, guard validation and start
evidence. No new owner, numerical pin, data payload, lineage or
Event sampling is required by a successful fresh start: its owned
previous token is moved into the new current. A failing phase returns
the same actual Event, with genuine earlier-completed and active work
receipts; work already spent is not refunded fictitiously. The existing
paid phase cancellation barriers remain. Exact one-short and true
before/after-action/data/seal cancellation cases are part of the
executed independent R gate.

Existing subsequent N4b/N4c2a fees, one real lower trial per advance,
actual next-knot lookup and BE numerical/physical charges, guard reads,
localization and base Decisions remain unchanged. No restart charge,
extra old program sample, Event coefficient, synthetic Initial or
separate numeric authority.

There is no new metadata shell or role constant. The N4c2b combined
scope already prices the original endpoint-localizer operation roles;
the old cursor/pending history was consumed at genuine N4c2b success,
and only the actual Event token enters this new segment. Independent
resource verification should check exact start work, real owner/pin
counts, one-short and cancellations, forward history owner/lineage,
actual normal cleanup or newly retained pair, and unchanged quote/fees.
The role quote is not a stack/RSS or wall-clock guarantee.

Additional executed groups verified one clear post-Event macro followed by a new crossing retaining actual older/current and midpoint/fine, a second genuine same-time Event at t=3/8 s with V=4 and unchanged i_L=63/32 (energy 3969/2048 J), and explicit later BE/BDF2. Another genuine right ramp produced estimator discrepancy 1/16 (rejected); the smaller retry discrepancy 1/64 passed and produced an eligible second-leg crossing. These were actual runs, not inferred from the first Event.

Reproduce:
```sh
python -B validation/native-adaptive-post-event/restart_oracle.py | cmp - validation/native-adaptive-post-event/reference.json
cargo test --locked --offline --test native_adaptive_post_event_public_v
cargo test --locked --offline --test native_mna_post_event_restart_resource_public
cargo test --locked --offline --lib n4c2c_
```
No new scale, performance, CLI Event support, arbitrary automatic switches or continuous root is claimed.


## 中文说明

**证据状态：**N4c2b 已完成并发布，真实验证了保留的实际细步终点接入直接
Event 事务。N4c2c 是对**已有公开接口**在真实 Event 后启动新的自适应 BE/
守卫定位段进行了独立验证；以下为先冻结的独立有理数参考及实际核对结果。
不另造 resume 方法、求解器、谱系或新收费，也不改旧接口或容差。

使用既有 N4c2b 组合授权，通过 permit.endpoint_mut() 借用同一真实内层权限。
将真实成功 Event 令牌、实际绑定的右程序、同一真实编译结构以及调用者指定的
新自适应策略、守卫、新定位策略交给现有
begin_native_mna_adaptive_be_guard_endpoint_localizer_v1。成功时实际 Event
成为新游标 current，older=None；计数归零、next_h 使用新策略、状态 Ready，
旧区间/上限/重试上限/定位基线均无，待用状态对为空。原 Event 时刻、步索引、
谱系、数值 owner 和共同驱动权限不变。计数归零只表示新段真实尝试计数，
不是把物理时间、原真实接受步或全局谱系重置为零。失败返回原实际 Event 令牌
及原有类型化错误。

调用既有 advance_native_mna_adaptive_be_guard_endpoint_localizer_v1，每次
至多一个真实宏步试算：Coarse 和 Midpoint 实际从 Event 进行严格正时间 BE；
Fine 实际从真中点进行 BE，沿真实共享谱系，不读取 Event 缺失的 h 为隐式
系数，不伪造 Initial。已有误差估计、严格物理审计、守卫方向谓词与新第二段
保留规则完全不变。当前样本可为真实 Event，未来样本必须是真 BE；初值正好
位于守卫阈值并不自动形成新跨越。真实清除则提交真正的新相邻中点/细步；
新合格第二段跨越则保留两真状态，旧 Event 仍为滚动 current，绝不复用旧
N4c2b 已消费区间。第一段窄跨越仍须真缩步重算。没有自动重新启动旧游标、
连续根或自动任意事件系统。

直接显式 BDF2 以 Event 为立即前一状态仍在访问 h 前拒绝，不能当成零时间步。
先走一个真实正时间 BE 后才允许 Event 为 BDF2 较老相邻历史。新自适应段本身
使用真实 BE 试算，不新增跨同一时刻 Event 的 BDF2。

独立有理数预期：沿已发布 N4c2b 的 V/R/L，R=L=1，真实右 V=3 V，已接受
Event@1/8 s [3,−135/32,39/32]。顺序为节点电压、V 源支路电流、电感电流。

1. 新守卫上升电感阈值3 A，新 h=1/8 s，end=3/8 s，两次真实宏步预算。
   预期首轮中点@3/16 s [3,−141/32,45/32]、细步@1/4 s
   [3,−147/32,51/32]；第二轮中点@5/16 s [3,−153/32,57/32]、
   细步@3/8 s [3,−159/32,63/32]。两轮真实按原逻辑清除、提交新的相邻
   状态，Finished，计数两次实际 issued/completed/accepted，无新旧区间或
   待用状态。
2. 真实 Event 后新守卫电感阈值3/2 A=48/32 A；新 h=1/8 s、宽度1/16 s、
   只允许一次宏步，零额外细化。理论 Event 39/32、中点45/32、细步51/32 A，
   新第二段首次跨越。预期保留这次真实新中点和细步，EndpointReady；原 Event
   滚动 current 不变、older=None，全新实际区间而非前一段历史。实际候选必须通过
   独立测试核对来源、状态 owner、谱系、原始时刻及真实估计/物理回执。
3. 错旧程序、错上下文、取消、无效新宽度/守卫单位/结束时间/实际右程序范围等
   必须真实拒绝并返回完全相同的 Event。正确重试仍消费原令牌，不另造 Initial。

新段开始完全复用真实付费：LocalizerValidate64、GuardValidate64、Start128，
合计 **256 工作额度**，三次各自真实密封。前置元数据认证本身不收费；成功只
移动已有真 Event，不新建数值 owner、pin、payload 或谱系。少工作预算和取消按
实际付费前缀与错误返回原 Event，不伪造回滚。后续真实每步/每试算/守卫费用为原
有路径；组合范围已有元数据角色，不增新的角色或收费。独立资源验证将核对真实
收费、owner、取消、实际历史和清理，不把元数据角色等同于物理栈/RSS。

上述独立验证已实际通过：4数值组、4公共资源组、1私有组（15处真实付费取消），Debug 与 O3 均通过，8公共组直接 O3 1 MiB 通过。增加验证了清除后再次新跨越、第二次同刻 Event（t3/8 s，V4，电感电流63/32 A、储能3969/2048 J不变）与后续真实 BE/BDF2；右斜坡估计误差1/16真实拒绝，缩步后1/64通过并保留合格新第二段。默认1405、扩展1443项测试零失败，53忽略，49验收、三套严格Clippy、离线WASM与6项Node、CLI、80固定+82自适应旧输出逐字节（含费用及状态）通过；原生发布及四离线产物 SHA 与父提交一致，生产求解器未改。远端CI另验。
不宣称连续根、自动任意事件、任意拓扑切换、储能重置、冲量、命令行 Event、
MATLAB/Simulink 对等或未经验证的性能。
