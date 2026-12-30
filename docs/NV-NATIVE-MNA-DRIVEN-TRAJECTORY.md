# Explicit driven MNA rolling trajectory (N2d1a)

[English](#contract) · [简体中文](#中文说明) · [Driven BDF2](NV-NATIVE-MNA-DRIVEN-BDF2.md)

## Contract

Use `create_native_mna_driven_trajectory_context_v1` (or its exact
metadata quote) with the caller's real limits and slots. The private
trajectory permit contains the existing driven authority, not a second
context/lineage or numerical kernel.
`JobBudgetV1::start_native_mna_driven_trajectory_v1` performs the genuine
existing native Initial acceptance with the actual structure, source
program, guess and explicit initial time. The returned cursor owns the
actual accepted current state; no separate clock or step counter.

Call `advance_native_mna_driven_trajectory_v1` with the genuine cursor,
structure and program, explicit `BackwardEuler` or `Bdf2` and actual
target time, optional actual pinned guess (`None` uses current values),
GMRES/nonlinear policies and cancel flag. BE is the genuine startup;
BDF2 without an older token checks actual admission, job, permit and
current history before typed `MissingHistory`, with zero paid work and
no numeric read. No silent BE fallback, time clipping or automatic retry.
Normal steps call precisely the prior driven BE/BDF2 paths with their
existing source, time, coefficient, sampled endpoint, nonlinear,
physical and publication semantics. Wrong identities and actual lower
failures retain exact typed evidence, current/older tokens and accepted
step index. Already-spent work is not refunded. The successful prefix
is genuinely accepted, not a whole-trajectory rollback promise.

After the lower successful irreversible accepted-state commit, only
infallible ownership moves rotate the genuine current and older states;
the obsolete older token is returned, never silently dropped in the
transaction. The receipt enum contains the actual BE or BDF2 receipt
(including true previous/older lineage keys in BDF2). Read current and
older descriptors/values/slices without transferring solver authority.
The caller can stream result data and explicitly release `retired`;
cleanup of that real numeric owner happens outside successful advance.
If cleanup triggers cancellation, a later step observes it; prior
success is not retroactively rejected. No duplicate state vector or
hidden history archive. The cursor retains at most two state tokens;
actual caller-retained retired tokens still occupy tracked ownership and
capacity. Array size/steps depend on actual resource limits, checked
representation and caller policy, not an arbitrary trajectory count cap.

Seven typed simultaneous role positions price dedicated context scope,
actual Initial, missing-history bind, BE/BDF2 lower paths, move/return,
unchanged cursor + actual error and construction. Non-test x64 actual
roles [18632,12161,19745,19745,7513,9161,384], scope 19745; lib-test actual
[18688,12161,19801,19801,7513,9161,384], scope 19801. Existing driven and
generic scope/role tables unchanged. Logical admission metadata is not
an RSS measurement. Old exact lower work/receipts are reused, no extra
O(1) dispatch work. This is a pull API with explicit discrete endpoints,
not automatic time grid, adaptive local-error control, event localization
or continuous-time solution guarantee.

## Verification

Independent debug and optimized numerical gates (4 groups, 13 raw rows byte-identical): exact-rational ramp includes Initial→BE→fixed BDF2→variable
BDF2→BE restart→fixed BDF2, actual same-owner/distinct genuine lineage,
actual corrected eight-state-bank candidate and independent 100,000-node
connected chain, 399,999 device records and 200,000 unknowns. Failure
controls cover missing history, repeated/nonfinite/exterior targets,
invalid BDF2 ratio, physical veto and genuine retry without key advance.

Independent debug and optimized resource gates (5 groups, identical
actual role proof) compares the actual lower API and
rolling API receipts/debits/owner lifetimes, real same-owner 100k RC banks,
missing-history authority and sample-drop cancellation, true last retired
owner caller release, actual 7/8-byte row admission and competing
Publish63/64, and exact new/old role quotients. Both public debug and optimized tests
were run including explicitly supervised connected100k four-step trajectory.

Full Linux default 1,194 and expanded 1,232 passed, zero failures,
36 explicitly ignored (new 100k-node test separately run). All 1,266
previous expanded test names remain; exactly two new public trajectory
tests. Strict format, three strict Clippy configurations, 49/49 independent
example acceptance, optimized CLI, offline WASM/Node (17 FFT vectors,
8,074 bitwise components, zero network), CLI calc/project/run/verify all
passed. CLI/HTML/WASM bytes equal the prior build. [Standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52817643682) passed; opt-in pending.

Public reproduction:
```sh
cargo test --locked --offline --test native_mna_driven_trajectory_public_v -- --nocapture
cargo test --locked --offline --test native_mna_driven_trajectory_public_v -- --ignored --exact public_driven_trajectory_100k_nodes --nocapture
```

## 中文说明

N2d1a 提供真实滚动仿真入口：以统一原生初始状态开始，调用者每步
显式选择BE或BDF2并指定实际目标时间，可提供真实猜测或直接使用当前
状态。没有前序真实历史时先做资源准入及真实身份检查，再零工作拒绝，
不会自动切换求解器。

复用同一残差、数值迭代、实际源采样与严格物理审计。实际成功才推进
真实谱系，错误原样返回且保留当前及前序状态，已投入资源不伪装回退。
成功之后仅移动真实所有权，旧历史随结果返回，交由调用者在事务外释放；
不能因释放时发生取消而把已接受结果说成失败。内部最多保留两份历史，
调用者自己保留的旧输出仍真实计入资源。无固定步数上限，不代表无限内存。
非测试构建专用元数据额度19745、测试构建19801；旧专用和通用额度不变。
实际独立数值4组，调试及优化13行原始证据逐字节一致；调试和优化资源5组及角色证据一致，真实连通10万节点、399999条记录、20万未知量及四步滚动公开测试通过。
Linux默认1194、扩展1232项通过，0失败、36明确忽略（新增10万节点单独实跑）；原1266个扩展名称全部保留，仅新增2项。严格格式、三配置Clippy、49/49独立验收、优化CLI、离线WASM/Node（FFT17组、8074位级分量、零网络）及CLI冒烟通过，产物与前版逐字节一致，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52817643682)通过，扩展待验。
本轮只提供显式逐步推进，不宣称自动误差控制、自适应、连续功积分或事件定位。
