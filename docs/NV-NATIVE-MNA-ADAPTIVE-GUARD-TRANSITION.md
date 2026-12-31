# Native caller-declared endpoint Event → fresh segment transition (N4d1)

[English](#interface) · [简体中文](#中文说明) ·
[Consuming genuine endpoint Event (N4c2b)](NV-NATIVE-MNA-ADAPTIVE-GUARD-ENDPOINT-EVENT.md) ·
[Explicit fresh adaptive continuation (N4c2c)](NV-NATIVE-MNA-ADAPTIVE-POST-EVENT.md)

**Evidence status:** N4c2b and N4c2c published the separate Event-handoff and fresh-begin paths. N4d1 joins them with the caller-declared bounded plan and independently passed actual verification: V4/R4 public plus R1 private (11 actual pre-/intercommit/paid cancellation cases) in normal-stack Debug and O3; all public groups passed direct O3 1 MiB. Independent post-code connected scale passed Debug, O3 and direct O3 1 MiB: 100,000 nodes, 404,054 devices, 150,000 unknowns, actual Event and fresh Begin, followed by a real complete explicit macro. All coordinates and ownership checked; capacitor storage unchanged 25,000 J, source/resistor power 2,921,440 W. Full local gates: 1,414 default / 1,452 expanded passed, zero failures, 54 ignored (the new scale explicitly ran); 49 acceptance checks, three strict Clippy configurations, release, offline WASM and six Node checks, CLI smoke, 80 fixed + 82 adaptive old wire cases byte-exact with fees and status. Remote CI for this commit is separate.

One explicit declaration attempts at most one genuine consuming endpoint
Event and one genuine fresh adaptive segment begin. These are **two
different commits**, not an atomic rollback across a physical event.
If the first fails, the actual previous endpoint cursor is returned. If
the Event publishes and the second fails, the actual accepted Event and
full completed Event receipt are returned in an opaque pending-restart
state. Restart can be retried with the immutable declared policy and
actual live right program without repeating Event work. There is no
automatic guard-to-event switching, root interpolation, state reset,
impulse, topology change, Event CLI or new numerical solver.

## Interface

Use ruat::resource_context_v1::ledger_v1.

- **quote_native_mna_adaptive_be_guard_transition_context_v1(request, slots)**
  and **create_native_mna_adaptive_be_guard_transition_context_v1(request, slots, cancel)**
  provide the dedicated quote and actual single context plus
  NativeMnaAdaptiveBeGuardTransitionPermitV1. It contains the real existing
  endpoint-event authority, borrowed via endpoint_event_mut(). Through
  endpoint_event_mut().endpoint_mut() the caller uses existing actual
  Initial, endpoint localization begin/advance and shared driven permit.
  There is no independent Event or adaptive lineage.
- **NativeMnaAdaptiveBeGuardTransitionPlanV1** holds explicitly declared
  event_gmres, event_nonlinear, restart_policy, restart_guard and
  restart_localization_policy. These are the existing solver and
  fresh-segment types. The actual old/right programs and pinned Event guess
  remain separate borrowed inputs. The plan does not fabricate program
  authority. Fresh policy limits continue to bound future explicit
  adaptive attempts.
- **transition_native_mna_adaptive_be_guard_endpoint_event_v1** on JobBudgetV1
  takes the actual combined transition permit, compiled structure, guess,
  old live program, right live program, owned actual EndpointCursor,
  plan and cancellation signal. Success returns (actual new endpoint
  localizer cursor, NativeMnaAdaptiveBeGuardTransitionReceiptV1);
  the complete receipt contains event, restart and plan.
- Failure returns NativeMnaAdaptiveBeGuardTransitionFailureV1, an exclusive
  owning variant:
  - EventFailed { cursor, error }: the original whole endpoint cursor and
    actual EndpointEventError; **no fresh begin attempted**.
  - RestartFailed { pending, error }: a real committed Event and its
    completed evidence held within
    NativeMnaAdaptiveBeGuardTransitionPendingRestartV1, and the actual
    LocalizerError from the fresh begin. **No original cursor remains**,
    because the Event consumed it.
- **retry_native_mna_adaptive_be_guard_transition_restart_v1**
  takes the actual combined permit, structure, actual right live program,
  owned pending-restart state and cancellation signal. It returns the
  actual new endpoint cursor and combined receipt, or (the pending,
  actual LocalizerError) again. No old program, Event guess or new policy
  is supplied. It does not sample again, solve Event again or publish
  Event again.

Schematic use, after the caller has localized an actual genuine checked
fine endpoint with this same underlying authority:

```rust
use ruat::resource_context_v1::ledger_v1::*;

let plan = NativeMnaAdaptiveBeGuardTransitionPlanV1 {
    event_gmres,
    event_nonlinear,
    restart_policy,
    restart_guard,
    restart_localization_policy,
};
match job.transition_native_mna_adaptive_be_guard_endpoint_event_v1(
    &mut permit, &structure, &event_guess,
    &old_program, &right_program, cursor, plan, &cancel,
) {
    Ok((fresh_cursor, receipt)) => {
        // Genuine Event and fresh Begin each completed.
        // Caller may explicitly request a later advance.
    }
    Err(NativeMnaAdaptiveBeGuardTransitionFailureV1::EventFailed {
        cursor: original, error,
    }) => {
        // Original actual ready endpoint cursor still intact.
    }
    Err(NativeMnaAdaptiveBeGuardTransitionFailureV1::RestartFailed {
        pending, error,
    }) => {
        // Genuine Event already published. Keep this actual pending value.
        // Retry only the explicit restart when appropriate.
    }
}
```

The [independent public integration test](../tests/native_adaptive_guard_transition_public_v.rs)
specifies actual context/structure/program binding, localization, the two
commits, real failures, retry/escape and explicit later advancement.

### Pending restart and explicit escape

The private non-Clone pending state exposes read-only
event_descriptor(), event_values(), event_as_slice(), event_receipt(),
plan() and right_program(). The descriptor/pin belong to the actual
accepted Event; the right program identity is read from that token,
which is the same actual program recorded by its completed receipt. It
does not store a separate caller-authored program identity or permit
reconstruction of an accepted token.

The immutable saved plan is used for every explicit retry. A retry under
a wrong/foreign program or equal-value different generation fails genuine
Begin authentication and returns the unchanged pending, rather than
consuming it. A caller who decides to abandon orchestration (for example,
an intrinsically invalid saved fresh endpoint) may explicitly consume
pending.into_event(), returning the actual accepted Event token, actual
completed Event receipt and original declared plan. A separate manual
begin under a changed policy is then possible using the existing API;
that is not a mutation of the pending plan and does not silently lose
the completed physical evidence.

## Two physical/ownership boundaries

### First commit: actual consuming Event

The existing N4c2b consuming endpoint-event transaction actually
authenticates the original rolling cursor/program, actual qualifying
pending midpoint/fine relation, guess/source/structure and both live
programs. It uses the actual retained fine as previous, takes one genuine
right-program PWL sample at its exact raw time, runs the shared N4c1
Event method and unchanged strict independent physical audit, then the
real Publish/final admission. Right program must be a different real
drive-owner generation bound to the same source/structure. Real C
differential voltage and L current continuity, instantaneous
physical power/storage, absent interval energy and real h=None
remain N4c1 rules. No extra event eligibility logic or sample is added
by the transition.

If any Event step or final admission fails, EventFailed returns the
original actual cursor including true rolling state and pending pair.
There is no accepted Event or attempted restart in this branch.
Actual spent work is retained. Wrong old/right/same program, real
physical contradiction, right sample exterior, work limit and precommit
cancellation are genuine existing typed lower failures.

When Event publishes, the existing consuming handoff already consumes
the old cursor and releases its real pins as appropriate. It returns a
true new Event token with actual raw fine time, previous fine lineage,
step index+1 and actual new lineage from the shared permit, plus its full
receipt and real bracket. N4d1 retains that genuine evidence and immutable
plan in the private pending state. It does not hold the consumed old
cursor or reconstruct its pins from descriptions. A still caller-owned
guess or other alias remains live according to normal actual ownership.

### Second commit: actual fresh Begin

The same ordinary published N4c2c fresh endpoint-localizer begin now
consumes the actual accepted Event under its actual live right program
and the caller's saved new policies. It authenticates the Event; it
does not synthesize an Initial or use an elapsed h from the Event.
If successful, new current is exactly that Event token, older=None,
fresh counters zero, next_h=fresh initial h, guard/localizer state Ready
and no old bracket/baseline/ceiling/retry cap/pending. The actual Event
time, step, owner and global driven lineage are unchanged. There is no
future numerical trial in this transition operation.

Restart settings are validated by the genuine existing Begin, **after**
the first Event commits. If the declared fresh policy is invalid, the
actual Event can still be physically accepted; an honest partial result
is returned rather than inventing a rollback. If cancellation arrives
after Event publication, Begin Entry is the actual refusing stage and
RestartFailed retains the completed Event and true receipt. A later paid
restart refusal retains that actual Event plus the existing typed error
and genuine paid prefix. No hidden second Event, sample or republish.

The caller may explicitly advance the new cursor under the new program.
An immediate direct BDF2 previous Event remains a typed invalid history
phase before h access; after a real strictly later BE, the accepted Event
may be the older adjacent BDF2 history. No automatic BDF2 across a
same-time Event, no loop automatically performs a second transition. A
new actual eligible endpoint and a new caller-declared operation are
needed for another transition.

## Independent mathematical references checked by executed tests

The [independent Fraction oracle](../validation/native-adaptive-guard-transition/transition_oracle.py)
emits the [exact reference JSON](../validation/native-adaptive-guard-transition/reference.json).
The numerical preregistration calls genuine actual numerical paths; the
reference arrays describe exact expected values, not pre-created accepted
states. The small worked cases build on the genuinely published N4c2b
and N4c2c evidence.

### 1. Genuine declared success followed by explicit advance

Single-node V/R/L, R=L=1. Left Initial [1,−2,1], PWL V(t)=1+8t,
actual prior checked pair:
midpoint t=1/16 s [3/2,−83/32,35/32], fine t=1/8 s
[2,−103/32,39/32]. State order [node voltage, V source branch current,
inductor current]. Genuine N4c2b handoff under new right V=3 V yields
same-time Event [3,−135/32,39/32]. Stored inductor energy is 1521/2048 J;
instantaneous source power 405/32 W = resistor 9 W + inductor 117/32 W.
The expected fresh Begin uses the same actual Event at t=1/8 s,
older=None, unchanged actual Event lineage and owner, all fresh counters
zero, no interval energy and no future step in the transition receipt.

For a caller-declared valid fresh policy, high current guard, h=1/8 s,
end of 3/8 s, explicit subsequent advance (not automatic) gives the exact
expected new midpoint at t=3/16 s [3,−141/32,45/32] and new fine at
t=1/4 s [3,−147/32,51/32]. The independent verification must use genuine
numerical and physical acceptance and actual owner/lineage evidence.

### 2. Another explicitly declared transition, not automation

Begin new segment from actual first Event with fresh rising inductor
threshold 3/2 A, h=1/8, width1/16 and one last allowed attempt. An actual
subsequent advance should see second-leg 45/32→51/32 A, yielding a
new genuine checked fine at t=1/4 s, with rolling prior actual first
Event. Caller then explicitly declares another new right V=4 V program
and new plan. Expected second actual Event [4,−179/32,51/32] at t=1/4,
instantaneous source 179/8 W = R16 W + L51/8 W, stored L2601/2048 J,
interval energy absent. Actual second Event uses actual second fine
predecessor and same global lineage, not old consumed endpoint data.
Expected new second cursor holds that real second Event and fresh
policy/counters. Each caller operation still attempts at most one
actual Event and actual Begin.

### 3. Event failure is not restart failure

Independent two-node V||C/R + separately driven resistive guard:
node a has parallel V=1 V, C=1 F (initial difference1 V), R=1 Ω;
node b has own R=1 Ω and I(g,b)=1+8t A. True left Initial [1,1,−1,0],
midpoint [1,1.5,−1,0], fine [1,2,−1,0], with order
[v_a,v_b,i_V,i_C]. Genuine checked endpoint at1/8 s; prescribed right
V(a)=2 V conflicts with actual C voltage1 V at same time. Expected
genuine lower Event failure after real sample/eval, returning original
cursor and no attempted restart. A distinct compatible right program
V(a)=1 V, I(g,b)=2 A may genuinely accept [1,2,−1,0] with stored 0.5 J,
source/resistor each 5 W and absent interval energy, provided the actual
shared solver and physical audit succeed. The independent case must
show no fabricated reset or preflight-only contradiction.

### 4. Restart failure after actual Event commit, retry and escape

An independently valid physical Event with invalid fresh end (e.g. at
Event time) is a real committed Event followed by existing Start
validation failure. The expected RestartFailed has the genuine Event
token, actual completed receipt and immutable plan, not old cursor.
A repeat using the same invalid saved policy should fail the actual Start
again after the true existing Begin charges; no second Event lineage,
sample or solve. Wrong/foreign or equal-value different-generation right
program must fail genuine metadata authentication without work and keep
pending. The caller can explicitly abandon immutable plan via into_event,
retaining the actual Event receipt and original plan, then manually begin
with a valid fresh policy through the existing API.

A separate genuine intercommit cancellation case is independently
specified: inject cancellation only after successful actual Event
publication before Begin; actual Begin Entry refuses with zero paid
Begin work, preserving true Event receipt. Explicit retry after transient
cancellation clears executes only the genuine Begin. A cancellation
before Event's actual final admission instead returns EventFailed with
original cursor and no completed Event. These two cases must not be
conflated.

## Actual resource scopes and executed verification

Successful declared transition charges the actual N4c2b handoff
(same genuine N4c1 Event fees for equivalent inputs) plus existing Begin:

| Genuine restart action | Work credits |
| --- | ---: |
| LocalizerValidate | 64 |
| GuardValidate | 64 |
| Start | 128 |
| **Total successful restart** | **256** |

Event incurs genuine existing ValidateTime64, actual sole right PWL
lookup/sample, actual numerical/physical acceptance and true Publish64.
No implicit coefficient pool. There is no additional plan, transition,
intercommit, retry-wrapper action or payload fee beyond those actual
operations. There is no second sample, guard/localizer Decision or adaptive
trial during restart. EventFailed pays no Begin, RestartFailed retains
completed actual Event work and genuine paid Begin prefix (possibly zero),
successful retry pays only actual Begin 256. A failed begin's actual
spent prefix remains spent; the later successful combined receipt contains
the original completed Event plus actual successful Begin, not a fabricated
aggregate or refund. Direct existing scopes retain original quotables/fees.

NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_ROLES_V1 and
NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_SHELL_BYTES_V1 price actual
combined scope plus phase-specific plan, one bounded first-phase slot/
actual error/receipt and retained completed Event receipt during real
fresh Begin. No other numerical context or duplicated solver, no hidden
untracked heap. Actual Event and Begin occur in separated phases. Old
cursor is consumed before fresh Begin on Event success; no old pending
pair and new Event computation are fabricated concurrently. Genuine Event
token moves once into new cursor or returned pending on restart failure.
The quote is bounded inline role accounting, not a process stack/RSS or
wall-clock claim.

Executed independent R verification covers actual direct-fee equality + real
256 Begin, actual consumed-old cursor/alias ownership, true Event
Publish one-short versus fresh Start one-short, invalid plan/explicit
escape, exact metadata admission and one-byte-short. Private actual
checkpoint probes distinguish pre-Event final admission cancellation
from cancellation after genuine Event success before Begin, and genuine
LocalizerValidate/GuardValidate/Start action/data/seal cuts with
actual paid prefixes and immutable retry. No added fee or product
cancellation barrier is inserted at the intercommit test checkpoint.

Reproduction commands:

```sh
python validation/native-adaptive-guard-transition/transition_oracle.py | cmp - validation/native-adaptive-guard-transition/reference.json
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_adaptive_guard_transition_public_v
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_mna_declared_transition_resource_public
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --lib n4d1_r_precommit_vs_intercommit_and_paid_begin_cuts
cargo test --release --locked --offline --test native_adaptive_guard_transition_scale_public_v -- --ignored --nocapture --test-threads=1
```

The separately preregistered references passed the actual Debug/optimized gates and local full suite. The scale supplement independently checked actual two-commit state, three later adequate BE solves, exact source/resistor work and storage, lineage and coalesced ownership. N4d1 does not establish continuous roots,
automatic arbitrary event switching, resets/impulses or topology
changes, new wire/CLI, MATLAB/Simulink parity or unverified performance.

## 中文说明

**证据状态：**N4c2b 与 N4c2c 已分别公开验证真实终点 Event 和显式新段开始。
N4d1 将两条真实既有事务通过调用者声明的有限计划组织在一起。下面是独立预注册
有理数参考及实际通过的独立资源验证。

一次显式声明至多执行一个真实 Event 和一次真实新段 Begin，**是两个不同的
真实提交点**，不是物理 Event 的原子回滚。先执行既有 N4c2b 消费实际终点；
若第一提交失败，EventFailed 返回完整原终点游标及真实 Event 错误，未尝试
新段。若真实 Event Publish 已成功、但新段失败，RestartFailed 返回不透明真实
已接受 Event、实际完整 Event 回执、原声明不可变计划及真实新段错误；原游标
已按真实提交消耗，不能伪造退回旧状态。

接口为 quote_native_mna_adaptive_be_guard_transition_context_v1 /
create_native_mna_adaptive_be_guard_transition_context_v1。通过返回的组合权限
endpoint_event_mut() 借用实际原嵌套权限执行已有定位、显式 Event 等。计划
NativeMnaAdaptiveBeGuardTransitionPlanV1 包含 Event 的 GMRES/非线性策略，
以及新段自适应、守卫、定位策略；右程序必须是真实活跃程序而非描述符。调用
transition_native_mna_adaptive_be_guard_endpoint_event_v1 消费真实待用终点
游标，一次执行两个真实提交；成功返回真实 fresh cursor 和 event/restart/plan
完整回执，无自动下一步。若新段失败可用
retry_native_mna_adaptive_be_guard_transition_restart_v1 消费真实 pending，
按不可变原计划和同一真实右程序只做一次已有 Begin。不会再次采样、求解或
发布 Event。错误右程序即便数值相同但真实代次不同也拒绝并返回 pending。

Pending 暴露实际 Event 描述符、pin/数值、真实回执、原计划和真实右程序身份；
无可变策略或接受令牌构造。若原声明策略本身无效，可显式 into_event() 消费
pending，返回实际 Event 令牌、完整已完成 Event 回执及原计划，再由调用者手动
选择其他策略进入已有接口。这是明确脱离编排，不是把错误策略默默替换后重试，
也不隐去已完成物理证据。

真实先 Event 使用实际细步、真实左右程序、唯一一次右 PWL 采样和原共同求解/
物理审计；严格真实 C/L 连续性，瞬时功率储能，无 h0、区间能量或冲量。Event
成功后才释放原游标的滚动和待用 pin，仍有调用者真实引用的 owner 按正常规则
存活。随后新段用真实 Event 的原始时刻、谱系、步索引及实际 owner 作为 current，
older=None，独立新计数归零、next_h 来自新策略，没有旧区间和待用状态。共同
驱动谱系不重置。新段不先改 Event 的物理状态，也不做任何下一步试算；后续须
调用者显式 advance。直接 BDF2 以 Event 为最近历史仍拒绝；须先真实正时间 BE
后才可把 Event 作为较老相邻历史。

独立数学参考（已实际核对）：

1. V/R/L，R=L=1；原真实细步 t=1/8 s [2,−103/32,39/32]，新右 V=3 V。
   真实 Event 理论 [3,−135/32,39/32] 同一时刻，瞬时源功率405/32 W=
   电阻9 W+电感117/32 W，储能1521/2048 J，无区间能量。新段以实际 Event
   初始化；后续显式第一轮中点@3/16 s [3,−141/32,45/32]、细步@1/4 s
   [3,−147/32,51/32]，须由真实下层求出而不是编排自动制造。
2. 新段可另用真实电流3/2 A 守卫，实际显式 advance 后若真第二段合格，才可
   保留新的 fine@1/4 s 并由调用者声明第二次新右 V4 转换。理论 Event@1/4 s
   [4,−179/32,51/32]，瞬时源功率179/8 W=16+51/8 W、储能2601/2048 J；
   仍需真实第二 fine 谱系与两次实际提交，不自动循环。
3. 两节点独立守卫、并联 V/C/R 储能约束真实冲突示例：真实旧电容差分1 V，
   右程序强制2 V 时，应经实际采样、求值和真实下层拒绝返回原游标，不能伪造
   初始检查或重置。换真实不同代次兼容程序1 V 后可真实接续。
4. 物理 Event 已成功但 fresh end 无效，返回真实 Event pending，并保留真实
   Event 回执；相同不可变无效计划重试只执行真实 Begin 失败，不再次 Event。
   若选择修改计划，必须明确 into_event 后走原接口。Event 成功与新段 Begin
   之间注入取消，应实际 Begin Entry 拒绝、保留完成 Event 且新段付费零；
   Event 发布之前取消则实际 EventFailed、返回原游标，不能混为同一类失败。

收费：真实既有 Event 费用 + 新段实际 LocalizerValidate64、GuardValidate64、
Start128，成功新段合计256。失败保留真实付费前缀；EventFailed 没有新段费用，
RestartFailed 保留真实 Event 全部实际费用加新段已付部分（可能为零），成功
重试只付实际新段256。无新增编排费、额外右/旧采样或额外求解费。专用元数据角色
按真实阶段、实际计划、待用 Event 回执、有界结果槽与所有权移动计算；无并行两套
数值内核或未跟踪堆。独立验证通过真实费用、owner、发布少量预算/Begin 少量预算、元数据少一字节、实际11类取消、不可变重试与显式脱离。V4/R4公共和R1私有组Debug/O3正常栈通过、公共组O3 1 MiB直跑通过；十万连通节点、404,054个真实器件、15万未知量，真实Event与Begin双提交、后续完整真实宏步，C储能25,000 J不变，源/电阻2,921,440 W，全坐标与所有权通过；Debug/O3/1MiB通过。默认1414、扩展1452项测试零失败、54忽略（本规模单独实跑），49验收及三套严格Clippy、离线WASM与6项Node、CLI和80固定+82自适应旧输出逐字节（含收费及状态）通过。远端CI另验，不宣称未经验证的能力。

本阶段不新增求解器、连续根、自动事件、任意拓扑变化、冲量、储能重置、
命令行 Event 或 MATLAB/Simulink 对等能力。
