# Executable explicit driven MNA schedules (N2d1b)

[English](#contract) · [简体中文](#中文说明) · [Rolling trajectory](NV-NATIVE-MNA-DRIVEN-TRAJECTORY.md)

## Contract

A model-independent immutable schedule binds the caller's genuine pinned
F64 target times and U64 method tags of equal length, at least one entry.
Tag 0 is Initial at ordinal 0, tag 1 is Backward Euler at ordinal 1
and either 1 (BE) or 2 (BDF2) is allowed thereafter. An Initial-only
plan is valid with one actual target and tag. Real metadata checks
precede paid work. The plan scan authenticates genuine current pin
owners/job and uses an actual 64-credit metadata action and 16 credits
per actual time/tag pair, constant scratch and no vector copy. Scan
checks finite raw time, strict numerical increase (opposite signed zeros
compare equal), tag range and phase, in order. Nonfinite native F64
imports already refuse at the real source ingress; the plan's finite
check remains defensive. Failure preserves the actual paid prefix and
only those raw data words really read. No arbitrary schedule count cap.
A plan itself does not predict model domain, step-size or BDF2 ratio;
these belong to the actual lower solver. There is no hidden endpoint or
method correction.

Use `create_native_mna_driven_scheduled_context_v1`, then
`bind_native_mna_driven_schedule_v1`. The dedicated permit wraps the
existing real rolling trajectory authority, not another context or
lineage. `start_native_mna_driven_scheduled_trajectory_v1` authenticates
plan/job, pays an actual 16-credit selection of the genuine Initial
pair and calls the existing native Initial path. The returned private
scheduled cursor holds the genuine rolling cursor and borrowed plan.
`pull_native_mna_driven_scheduled_trajectory_v1` takes one actual next
target and tag from that same plan, paying a real 16-credit selector
before the existing rolling advance. The already accepted step index is
the sole local ordinal. Two runs using the same plan and context may
interleave genuine distinct lineage keys; each has its own genuine
previous/older states and index. No separate mutable clock or index.

Successful pull returns actual selection and actual rolling advance
receipt with its caller-owned retired state. Failure preserves current
and older state, accepted prefix and precise actual work/error receipt.
Retry addresses the same immutable ordinal; a permanently invalid next
target or method requires a revised plan and genuine restart rather
than a fabricated successful step. Existing source/guess/physical and
solver policies are unchanged, no hidden fallback. After genuine
commit only infallible ownership moves are performed, retired token
cleanup belongs to caller. An exhausted cursor authenticates actual
job, permit, plan and current pin, then returns `Finished` with genuine
last step index and zero paid selector/solver work; no supplied model or
guess is read for this no-op. This is a pull API, not a full-history
snapshot or all-or-nothing horizon transaction.

Actual schedule resource proof is in a dedicated nine-position typed
scope (bind, scan, selector, Done, three lower modes, return/error,
quote/create), separate from old scopes. Actual non-test roles
[1568,3016,4288,2992,18912,20049,20049,9440,384], shell20049;
lib-test [1568,3016,4288,2992,18968,20105,20105,9440,384],
shell20105. Old rolling/other scoped tables unchanged. Time/method owner generations
are genuine; no duplicate physical array or additional numerical
solver. Budget and representability determine actual admitted work.
Discrete endpoint accuracy and physical audit are not local truncation
error control or continuum integration. Automatic knot insertion,
adaptive integration and event roots are separate tasks.

## Verification

Independent numerical debug and optimized gates (19 raw lines byte-identical) covers five actual groups: rational RC
ramp and failed same-index retry, interleaved true runs and signed-zero
Initial-only completion, eight malformed actual plans and two true
nonfinite ingress refusals plus ratio/exterior lower refusals, actual
100,000-entry model-independent plan and a connected 100,000-node
399,999-record / 200,000 unknown numerical trajectory. No speed claim.

Independent actual debug and optimized resource eight groups (same role proof) include paid scan, actual
partial competitive work/cancel and selector 15/16, lower-equivalent
receipts/owners, interleaved genuine roots, Done and retired owner drop,
and exact scope/one-short checks. Actual prior raw regression byte-identical.
Public small and explicitly supervised connected100k tests passed in both builds
with an exact five-entry plan, four true steps and zero-work repeated Done.

Full Linux default 1,195 and expanded 1,233 passed, zero failures,
37 explicitly ignored (new connected 100k-node test separately run).
All 1,268 previous expanded test names remain; exactly two new public
schedule tests. Strict formatting, three strict Clippy configurations,
49/49 independent acceptance, optimized CLI, actual offline WASM/Node
(17 FFT vectors, 8,074 bitwise components, zero network) and CLI
calc/project/run/verify passed. Existing CLI/HTML/WASM bytes unchanged;
this new host API is not yet a user-facing physical CLI. Remote CI pending.

Public reproduction:
```sh
cargo test --locked --offline --test native_mna_driven_schedule_public_v -- --nocapture
cargo test --locked --offline --test native_mna_driven_schedule_public_v -- --ignored --exact public_driven_schedule_100k_nodes --nocapture
```

## 中文说明

N2d1b 提供真实可执行时间计划，使用同长度不可变F64时间与U64方法
数组，首项Initial，第二项BE，以后允许显式BE/BDF2。允许仅初始态
计划。实际绑定64工作额度，每对时间/方法16额度；真实依次扫描，常量
暂存，不复制数组。时间必须有限并严格递增；原生F64导入已经拒绝NaN/Inf，
计划内部保留防御检查。不得预先伪造时间差、系数、源域或求解结果。

真实初值及每次推进先为实际计划项计价16额度，然后调用唯一已有的
滚动求解事务。已接受步序号是唯一序号，真实同计划多个仿真可交错
运行。错误保留真实接受前缀及额度凭证，重试同一不可变时间项，禁止
隐藏回退/切步。真实返回退休状态，调用方在事务外释放，不累积隐藏历史。
结束态做实际身份检查后零计算返回Finished，不伪称推进或读取新模型。

调试及优化独立数值五组通过、19行原始证据逐字节一致，含10万真实计划项验证、真实连通10万节点、
约40万元件记录及20万未知量、同计划多根交错与真实失败重试。
独立调试及优化资源8组及全部旧原始证据通过；非测试专用额度20049，测试额度20105，旧专用/通用额度保持不变。
Linux默认1195、扩展1233项通过，0失败、37明确忽略（新增10万节点单独实跑）；原1268个扩展测试名称全部保留，仅新增2项。严格格式、三配置Clippy、49/49独立验收、优化CLI、离线WASM/Node（FFT17组、8074位级分量、零网络）及CLI冒烟通过；原CLI/HTML/WASM产物逐字节一致。本轮为原生宿主API，用户可用物理CLI将在后续集成。远端CI待验。
本轮仅显式离散计划，不声称自动误差控制、自适应、事件或连续功积分。
