# Native direct driven Event continuity transaction (N4c1)

[English](#interface) · [简体中文](#中文说明) ·
[Adaptive discrete guard localizer (separate)](NV-NATIVE-MNA-ADAPTIVE-GUARD-LOCALIZER.md)

A native Rust caller can explicitly change from one live, authenticated V/I
drive program to another at the time of a genuine, already accepted driven
state. The same compiled circuit topology, numerical MNA equations,
nonlinear controller and strict physical-law acceptance remain in use.
The transaction preserves capacitor differential voltage and inductor
branch current from the actual predecessor; source values can change at the
same time. It does not advance physical time, prescribe a storage reset,
infer an impulse, locate a continuous root, or change the circuit topology.
The discrete guard localizer is independent; its uncommitted sampled bracket
is not an accepted Event input.

## Interface

The public Rust namespace is `ruat::resource_context_v1::ledger_v1`.

- `quote_native_mna_driven_event_context_v1(request, slots)` and
  `create_native_mna_driven_event_context_v1(request, slots, cancel)`
  provide the explicitly bounded Event context and opaque
  `NativeMnaDrivenEventPermitV1`.
- `permit.driven_mut()` borrows the actual inner ordinary driven permit.
  It is the same lineage authority for Initial, backward Euler (BE), BDF2
  and the new direct Event acceptance. No second solver or duplicate
  trajectory clock is created.
- `JobBudgetV1::accept_native_mna_driven_event_v1` takes the Event permit,
  actual compiled structure, pinned initial guess, old live program,
  right live program, borrowed previous accepted driven token, GMRES policy,
  nonlinear policy and cancellation signal. It returns
  `(NativeMnaDrivenAcceptedStateV1, NativeMnaDrivenEventAcceptanceReceiptV1)`
  or `NativeMnaDrivenEventAcceptanceErrorV1`.

For an already authenticated structure and actual programs and accepted
`prior` (for an isolated verification example, see the linked test below):

```rust
let (event, receipt) = job.accept_native_mna_driven_event_v1(
    &mut permit, &structure, &guess,
    &old_program, &right_program, &prior,
    gmres_policy, nonlinear_policy, &cancel,
)?;
let (be, be_receipt) = job.accept_native_mna_driven_be_v1(
    permit.driven_mut(), &structure, &be_guess, &right_program,
    &event, later_time, gmres_policy, nonlinear_policy, &cancel,
)?;
let (bdf, bdf_receipt) = job.accept_native_mna_driven_bdf2_v1(
    permit.driven_mut(), &structure, &bdf_guess, &right_program,
    &be, &event, next_time, gmres_policy, nonlinear_policy, &cancel,
)?;
```

There is no Event target-time argument. The accepted token carries the exact
previous raw time bits (including signed zero), method `Event`, no h,
step_index advanced by one, the genuine predecessor lineage and the next
unique lineage of the shared permit. A sibling from the same predecessor
can have a different lineage even though its time and step index match.
The numerical state and actual program identity are carried by the returned
opaque token. The original predecessor is borrowed, not mutated or consumed.

The Event receipt contains `previous_program`, the authenticated old
descriptor, and `acceptance`, the complete genuine ordinary driven receipt.
Its `program` is the right descriptor; its `sample` is the actual single
right-program PWL sample, exact-knot or interpolated as appropriate. The
nested `acceptance` carries the actual state descriptor, initial numerical
evaluation, nonlinear decision, physical audit and paid time/publication
receipts. An Event's initial evaluation has method `Event`,
`history_owner_ids=[Some(prior owner),None]`, no discretization and no
coefficient receipt. The physical receipt authenticates that same history
and the actual converged evaluation descriptor.

## Authentication, continuity and rejection

The transaction authenticates the real context/job/permit, source,
compiled structure and guess, and the actual prior accepted history.
The old live program must authenticate against that structure and equal
the prior token's own program descriptor. The right live program must
authenticate against the same source/structure generation, and have a
different drive-owner generation roster. Rebinding the same generation
does not count as a change; a genuinely new generation with identical
numeric values is allowed. An old mismatch is typed
`Bind/PreviousState/WrongSource`; an identical right generation is
`Bind/RightProgram/SameProgram`. Old and right live-program authentication
failures are explicitly distinguished by `OldProgram` and `RightProgram`
in the Event error envelope; other actual existing errors are carried by
`Lower`. One genuine right-program sample is taken at the preserved raw
time, with no old resampling.

The shared residual `ResidualMethod::Event` uses the actual prior
numerical pin. With capacitor terminals f,t and inductor branch current i:

- C continuity row, unit V: `(v_f-v_t) - (v_f_old-v_t_old) = 0`.
- L continuity row, unit A: `i_L-i_L_old = 0`.
- KCL, prescribed sources and other applicable component stamps use the
  same shared MNA equation implementation.

There is no zero step size or implicit coefficient construction. Newton/
GMRES and represented V/A tolerance remain the genuine shared controller
and caller-supplied policy. The separate physical acceptance independently
uses outward interval differential voltage of both actual capacitor
states, or actual L current, and the unchanged strict 64-EPS local relative
storage bound. The instantaneous KCL, source laws, absorbed/source power
balance and stored energies are audited; no interval energy, branch work,
integration damping, reciprocal, BDF2 G quantity or diode interval work is
created. The actual physical record has `energy=None`. This is not a
certificate of an unmodelled physical impulse or a continuous trajectory
across the discontinuity.

Incompatible prescribed source and storage constraints must be refused by
the genuine lower solve/physical acceptance. There is no special reset,
tolerance relaxation, second solver or silent fallback. A successful Event
must be followed by a genuine strictly later BE step under the new program
before BDF2 resumes. BDF2 with Event as immediate previous phase is typed
`Bind/PreviousState/InvalidHistoryPhase` before h access; after actual BE,
the Event can be the older member of its authenticated adjacent history.
Same-time BE and BE under the old program are rejected. A further explicit
same-time Event can use a different genuinely authenticated right program.

## Independent reference examples

The [independent rational reference](../validation/native-driven-event/reference.json)
is generated by [event_oracle.py](../validation/native-driven-event/event_oracle.py);
the [actual Rust integration test](../tests/native_mna_driven_event_public_v.rs)
constructs, solves and audits the real circuit. Reference values are not
injected as future accepted history; a submitted iterate still has to pass
the actual shared residual/controller and physical acceptance.

Use V(a,g), R(b,g)=1 Ω, C(a,b)=1 F, L(a,g)=1 H and I(g,b), with
ground g. The vector order is [v_a, v_b, i_V, i_C, i_L]. Authored initial
capacitor differential voltage and inductor current are both zero.
Old V=2 V and I=0 A. The right program at t=1 s supplies V=3 V and I=1 A
(on its genuine interpolated path), and supplies V=4 V and I=3 A at t=2
and t=3 s.

| Actual phase | Time (s) | State |
| --- | ---: | --- |
| Left Initial | 0 | [2, 2, -2, 2, 0] |
| Left BE | 1 | [2, 1, -3, 1, 2] |
| Right Event | **1** | [3, 2, -3, 1, 2] |
| Right BE | 2 | [4, 3, -6, 0, 6] |
| Right BDF2 | 3 | [4, 3, -10, 0, 10] |

The non-ground capacitor's actual differential is 2−1=3−2=1 V
and the inductor remains 2 A across the Event. The capacitor's second
terminal actually moves, so the example would detect an incorrect
absolute-node continuity equation. Instantaneous source power is
11 W (= 9 W + 2 W), absorbed power is 4 W (R) + 1 W (C) + 6 W (L),
and stored energy is 0.5 J (C) + 2 J (L) = 2.5 J. There is **no**
elapsed interval energy claim. The subsequent real BE/BDF2 steps have
their normal, method-specific interval receipts. An exact-knot sibling
from a deficient source-current iterate also uses genuine nonlinear
correction, not a pre-filled accepted state.

For an ideal V source directly parallel to C with actual accepted
differential 1 V, a new prescribed V=2 V at the same time contradicts
continuity. The independent test sees an actual sample and numerical
evaluation, then genuine lower Solve/Physical rejection, preserves the
original history and checks owner/pin/reservation cleanup; the specific
lower error is not replaced with synthetic preflight refusal. A subsequent
same-value but distinct program tests authentic raw -0 time and +0 right
knot matching without replacing raw timestamp. The resource test verifies
genuine same-time siblings and explicit repeated Event with distinct
generations, not an implicit event loop.

## Resources, cancellation and reproduction

The dedicated shell is computed from actual shared driven role sizes and
bounded Event references/descriptor/error/result roles.
`NATIVE_MNA_DRIVEN_EVENT_METADATA_ROLES_V1` and
`NATIVE_MNA_DRIVEN_EVENT_METADATA_SHELL_BYTES_V1` expose that scope.
The shared acceptance ValidateTime64 and Publish64 are actual sealed,
separate paid actions; source metadata authentication itself has no numerical
read fee. Actual PWL sample lookup, evaluator and nonlinear charges retain
their original tariffs, and Event has no implicit coefficient pool. Event's
actual physical scan is 16/device, base device arithmetic 320/device, plus
the ordinary driven cursor 8/device, 3/node, final 1, and any actual
controlled/diode additions from the shared audit. With no controlled or
diode additions, successful audit is 344m+3n+1 (m devices, n nodes).
This is work-credit accounting, not a time forecast. No extra numerical
owner, history copy or duplicated physical scratch is allocated by the
Event wrapper. The temporary right sample is released before final
publication, including on failure.

Typed cancellation or a budget shortfall preserves actual paid prefix and
the prior token, with no committed Event lineage on failure. The resource
tests cover a one-short publication, exact metadata and one-byte-short
admission, genuine program generations, exact/interpolated sample paths and
real restart; private paid-boundary probes cover cancellation at actual
data, sample, stamp, audit, repin and final publication boundaries. A
successful retry continues the actual lineage rather than skipping a
failed transaction. No old fixed/adaptive wire or CLI event mode is enabled.

Run the independent reference and actual tests from the repository root:

```sh
python validation/native-driven-event/event_oracle.py | cmp - validation/native-driven-event/reference.json
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_mna_driven_event_public_v
cargo test --locked --offline --features runtime-scalable-value-experimental \
  --test native_mna_driven_event_resource_public
RUST_MIN_STACK=8388608 cargo test --locked --offline \
  --features runtime-scalable-value-experimental --lib \
  n4c1_r_actual_event_cancel_paid_boundaries
```

The oracle emits the separately authored reference to standard output; the tests use actual
immutable pins and validate results. The optional test-thread stack setting
is for the harness, not a runtime capability claim. These are direct Rust
Event/continuity fixtures, not general convergence, continuous-root
location, arbitrary physical switching, MATLAB/Simulink parity or
performance evidence.

## 中文说明

N4c1 是原生 Rust **直接同一时刻切换驱动程序**事务。调用者给出真实已接受
的前一状态、原来活跃的真实驱动程序和不同代的真实右侧驱动程序；不输入事件
目标时刻，直接使用前一状态原始时间位（含负零）。旧、右程序均须与同一个实际
源、编译结构及分支代次匹配，且原程序必须确实属于前一状态；相同驱动所有者
代次不能冒充切换，相同数值但不同真实代次则允许。

使用 `quote_native_mna_driven_event_context_v1` /
`create_native_mna_driven_event_context_v1` 创建专用资源范围；通过
`permit.driven_mut()` 借用同一个真实驱动授权，正常执行 Initial/BE/BDF2。
`accept_native_mna_driven_event_v1` 借用原状态及两个程序，返回真实 Event
状态和完整接受回执；旧程序描述符另列于回执，右程序及唯一一次真正 PWL
采样由原驱动回执记录。不会重采样旧程序。Event 的真实先序谱系为原状态，
步索引加一、独立新谱系来自同一授权；无 h、无离散系数回执。

统一 MNA 方程使用已有 Event 模式：电容约束为实际两个端子差分电压不变，
电感约束为实际支路电流不变，单位分别 V/A。独立物理审计仍使用严格 64-EPS
局部相对判据、外向区间、KCL、源定律和瞬时功率平衡，不放宽容差；记录实际
储能但不计算经过区间的能量、支路功、阻尼、G 能量或冲量，`energy=None`。
原状态借用而非修改，任何真实失败或取消不发布新谱系。

独立非接地电容/电感算例向量顺序为 [节点 a 电压、节点 b 电压、V 源支路
电流、电容电流、电感电流]：原 Initial [2,2,−2,2,0]；原 BE@1 s
[2,1,−3,1,2]；右程序 Event@同一 1 s [3,2,−3,1,2]。电容两端电压差
2−1=3−2=1 V（两个端子都变化），电感电流保持 2 A；瞬时源功率 11 W，
R/C/L 吸收 4+1+6=11 W，储能 0.5+2=2.5 J。真实右程序后续 BE@2 s
[4,3,−6,0,6]、BDF2@3 s [4,3,−10,0,10]，恢复正常区间能量审计。
另有真实插值点及精确节点同源兄弟状态，从不足猜测实际执行非线性纠正。

并联理想电压源与电容旧差分 1 V，右侧同一时刻强制 2 V 时，约束不相容；
真实下层采样、求值，然后求解/物理拒绝，不虚构重置或预先伪造拒绝，原状态
和资源所有权保留。Event 不能直接作为 BDF2 最近历史；先走右程序严格未来
真实 BE，才可用 Event 作为较老相邻历史恢复 BDF2。同时间 BE、旧程序 BE 均
拒绝；允许显式切换至另一不同真实代次的程序。

资源收费复用真实原流程：ValidateTime64、唯一实际右 PWL 采样、统一求值
及纠正、独立 Event 物理审计、Publish64；无隐式系数工作。物理源扫描每元件
16、基准算术 320、驱动游标 8、每节点 3、末尾 1，并保留真实受控源/二极管
附加收费。专用元数据按实际角色计算，临时右采样在最终发布前释放。取消与
预算不足保留真实已付前缀，不改变原状态或消耗未发布谱系。复验命令见上，
独立参考来自有理数计算。

该接口不依赖离散守卫局部定位器，不宣称连续根、自动检测/自动切换、任意
拓扑事件、储能重置、冲量、命令行事件支持或 MATLAB/Simulink 等价性。

## Actual local verification

Final Linux optimized CLI SHA-256
`2ce1e718f34bda8db45de84b7ea233563386de631bcc12289f049a1256e380c3`.
Two independent numerical groups, three public resource groups and two
private cancellation groups passed in standard Debug and optimized builds;
all seven ordinary targeted optimized tests also passed directly with 1 MiB
test stacks. The private evidence includes 13 genuine driven cancellation
boundaries, sealed ValidateTime and cancelled storage observer, plus real
undriven Event SourceCheck and Device cancellation with exact work prefixes.
Same-job same-owner adequate repin coalesces into the existing distinct pin
slot; exact actual pointer/owner and surviving token after guess drop were
verified, followed by final owner release. No hidden old sample, numerical
copy or interval energy.

A separate actual 50,000-bank connected model has 100,000 real nodes,
299,999 devices and 250,000 unknowns. Genuine old Initial and BE followed
by an Event using the actual full interpolated 100,000-source row passed
in both profiles with actual every-coordinate and wire-contact checks.
The exact synthetic adequate-guess case delivered source 550,000 W =
resistor 200,000 W + capacitor 50,000 W + inductor 300,000 W, retained
capacitor storage 25,000 J and inductor storage 100,000 J, no interval.
This is verified same-time consistency on this model, not general nonlinear
convergence, a speed comparison, or a claim about physical impulses.

All 80 historical fixed and 82 actual adaptive CLI lanes (including both
connected 100,000-node carriers) preserved every stdout/stderr/status byte
and actual resource fields; separate 80 digest replay passed. Final default
**1,380** and expanded **1,418** Rust tests passed with zero failures,
51 explicitly ignored (new connected scale run separately), alongside 49
actual acceptance checks, strict format/default/no-default/expanded Clippy,
offline WASM generation and six Node checks, CLI and historical wire gates.
The new actual direct Event/scale gates are included in Linux CI. N4b standard
CI passed; N4c1 remote results are not inferred from local gates.
