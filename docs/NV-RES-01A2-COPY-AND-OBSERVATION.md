# NV-RES-01a2 — Protected byte copy and quiescent observation refresh

[中文说明](#中文说明) · [Shared resource ledger](NV-RES-01A1-RESOURCE-LEDGER.md) · [Hardware-adaptive scaling architecture](NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md)

Two independently verified additive capabilities share the existing experimental `resource_context_v1::ledger_v1` implementation. They do not change the default numerical engine, use an operating-system probe, migrate existing Value types, or claim a numerical size increase.

## 01a2a: Actual out-of-place scalar patch

`JobBudgetV1::copy_with_patch` consumes a genuinely pinned immutable byte owner from the exact same active job, a source `ByteRangeV1`, and a scalar `ScalarBytePatchV1` destination range. It creates one new actual Vec with the selected logical length; the existing entire source owner remains charged and unchanged. The destination range is filled with the requested scalar and all other selected bytes are copied once. There is no zero-fill then overwrite, source cloning, scratch buffer or reading the overwritten source bytes. Each bounded prefix, fill or suffix chunk of at most 256 bytes is metered before source reads or writes. Exact work W=2n−p for output length n and patched length p. A zero-length patch is a genuine copy with W=2n; unchanged bytes still create a distinct actual owner. Checked wide bounds distinguish source and destination refusal; native allocation, cap and cancellation reuse the same pending-owner transaction as earlier zero fill.

The public reference created genuine nonzero bytes through seven scalar patches, then validated a nontrivial subrange and patch, exact raw bytes and alias identity. Five independent public groups, including real 1 MiB byte data, checked work, complete snapshots, full-owner quotas and refusal precedence. Seven independent actual resource test groups verified ten trace cases and thirteen cancellation points, actual copy-only read coordinates, paid-before-write callbacks, retention/drop ordering, actual capacity and pressure, stale shell accounting, concurrent work and competing reservation. In the preregistered n770/p257 control, segment credits 512,2,256,1,512 sum to 1,283. This is a real byte transform, not a general numerical array or a measured performance advantage.

## 01a2b: Mock observation refresh

The original `policy()` remains the immutable creation policy and metadata quote remains stable. `current_policy()` and `snapshot_observation_v1()` provide current results under the same mutex; tagged snapshots pair immutable policy, observation epoch and ledger counters. `refresh_observation_v1(facts,cancel)` accepts a strictly increasing opaque caller observation identifier only on a healthy fully quiescent adaptive context, without active jobs, pending reservations/pins, disk or worker leases. Existing committed owners may remain alive. Original finite project limits and requested headroom are unchanged; the pure resolver checks the new facts. Explicit and legacy profiles cannot silently switch to adaptive.

A valid fresh observation is defined as already accounting for existing owners and metadata. Its per-observation pending and materialized counters begin at zero, without refunding or resetting lifetime work/payload/peak/allocator counters or project committed capacity. Repinning an existing owner creates no new observed shell charge; a new owner creation, including zero-length and reused slots, charges its real buffer capacity and 256 logical owner-role allowance. Dropping an old owner after refresh releases numerical logical resident capacity but does not credit stale external headroom. Only a valid strictly newer commit clears observed pressure, including a valid known-zero remaining capacity which still refuses positive new allocation. No automatic refresh, no external sample authenticity claim; real OS sampling needs a separate quiescent capture gate because a caller ID cannot prove wall-clock freshness.

Six independently preregistered public cases passed in an actual optimized standalone Rust build; they checked full tagged policy/snapshot/receipt/error fields, real retained owners, strict stale/busy/unknown/disabled fact and cancellation behavior, cumulative work/payload and known-zero. Six independent actual resource groups verified real native capacity pressure, valid refresh recovery, exact deterministic final cancellation, real last-owner-drop versus refresh, open-job versus refresh race, retained counters and logical health/poison handling. The combined implementation's immutable role bound remained within 4096 logical bytes (ordinary combined 3984; disjoint refresh role3650), owner role88 within 256; no physical RSS claim.

Final Linux integration passed strict formatting/Clippy, all 774 feature tests (0 failed, 2 ignored), and actual optimized policy 2/2, ledger 7/7, ledger resource 8/8, public copy 5/5, copy resource 7/7, refresh resource 6/6 and public refresh 6/6. The policy and copy trace tables regenerate exactly with canonical LF. All 16 incumbent optimized artifacts plus C2 and sparse 01c optimized executables (18 total) regenerated byte-identical; default quality, 49/49 acceptance, actual WASM/Node, old raw outputs and dispatcher markers passed. Previous resource and policy tests pass unchanged. Published [3a6fd4a](https://github.com/yuchenmax88-wq/rust-matlab/commit/3a6fd4a15bafb857ffbeaa318f4624551c6c5b19) passed both [standard](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52304604006) and [opt-in](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52304604058) CI workflows. Full resource feature Linux 774/0/2, Windows 773/0/2, plus 41 optimized public/resource tests each. Downloadable RC unchanged.

## Reproduction

```bash
cargo fmt --all --check
cargo clippy --locked --offline --features runtime-resource-context-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-resource-context-experimental
python -I -B validation/runtime-resource-copy-patch-v1-prepare-resource-table.py > copy-patch-reference.rs
cmp copy-patch-reference.rs src/resource_context_v1/ledger_v1/copy_patch_resource_data.rs
cargo test --locked --offline --release --features runtime-resource-context-experimental --lib public_copy_patch_
cargo test --locked --offline --release --features runtime-resource-context-experimental --lib copy_patch_resource_public
cargo test --locked --offline --release --features runtime-resource-context-experimental --lib refresh_resource_public
cargo test --locked --offline --release --features runtime-resource-context-experimental --test resource_observation_v1_public
```

## 中文说明

01a2a 是真实不可变字节的受计量复制与标量补丁。原始物理所有者继续完整计价，新对象只分配一个真实缓冲区。只复制未覆盖的数据，补丁范围直接写，逐块先计费再读写，W=2n−p。取消或错误不会修改原对象或公布未完成结果。真实非零字节、公有接口五组、资源七组独立实际通过；覆盖 1MiB 字节数据、所有权/别名、取消点、实际容量、并发及精确工作量，不是矩阵性能测试。

01a2b 新增静止状态下的用户提供模拟资源观察刷新：原始政策和元数据报价不变，当前政策与带世代快照独立查询；无活动作业/待处理资源时才接受严格更新的标识。保留原所有者、项目预算及累计工作/载荷；新观察余量已包含旧存量，故新观察累计从零开始，不重复扣减旧内存，也不因旧对象释放而凭空增加采样后的余量。未知事实、非法观察、忙/取消、锁异常明确拒绝，只有有效更新才清压力状态。公有接口六组加实际资源竞态六组独立通过，包含真实原生分配压力、已保留所有者实际释放与刷新并发、作业开启竞争及取消。此处仍是调用者提供的模拟事实，不等同真实硬件探测。

最终 Linux 严格格式、Clippy 和 774 项完整功能测试（0 失败、2 忽略）通过，新复制/刷新优化回归与旧策略/账本优化回归均通过，公开参考可精确再生成；18 项旧优化制品逐字节一致，旧原始输出、49/49 及真实 WASM/Node 通过，下载 RC 不变。接下来将优先迁移原生 F64 计算载体，并在明确有限资源预算下实测百万/千万元素计算；实际硬件读数、安全采样与跨平台观测并行推进。当前未宣称大规模数值矩阵已实现。
