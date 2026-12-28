# NV-RES-01a1 — Shared resource ledger and real immutable byte allocation

[中文说明](#中文说明) · [Unified scaling architecture](NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md) · [Policy resolver](NV-RES-01A0-POLICY-RESOLVER.md) · [Design](NV-RES-01A-POLICY-LEDGER-DESIGN.md)

The second opt-in, platform-neutral resource foundation slice is implemented in `ruat::resource_context_v1::ledger_v1` under the same `runtime-resource-context-experimental` feature as 01a0. It creates real fallibly reserved, immutable zeroed byte buffers and shares them through one checked context/job ledger. It does not migrate existing numerical arrays or solvers, perform OS detection, execute actual disk I/O, spawn workers, implement COW mutation, refresh observations, or modify existing/default numerical limits. Those are separately gated steps.

## Public authority and lifecycle

`quote_resource_context_v1(request, slots)` resolves a finite policy internally and quotes the target-specific fixed-capacity metadata tables before allocation. `create_resource_context_v1(request, slots, cancel)` constructs one context. An externally constructed resolved-policy record is not accepted as authority. Four explicitly sized tables track active jobs, owners, reservations and pins. Generations distinguish reuse, and the last representable generation retires rather than wraps. These are caller-selected resource slots, not numerical dimension limits.

A context can open multiple jobs, subject to aggregate logical workers and each child's requested limits. Each job can reserve/release logical disk, debit cumulative work/payload and allocate a real tracked zeroed byte buffer. `PinnedBytesV1` grants immutable access and can share an opaque `TrackedBytesV1`; another job in the same context may pin the same owner. A distinct owner is charged globally once for full actual capacity, not once per alias, while each job is charged its full distinct pinned owner capacity. Duplicate pins in one job add no numeric buffer charge. No foreign-context adoption, public forgeable owner authority or unmetered mutable access. A committed owner may outlive the creating job and context caller; it holds the context authority until the last alias drops.

All reservations and counter transitions are checked under one mutex, without native buffer allocation or external callbacks inside the lock. Work is paid per bounded chunk of at most 256 bytes before initialization; cancellation after native reserve cannot suppress actual reported capacity inspection. Cap failures and cancellation release uncommitted allocations and preserve actually paid work. A pending output owner is prepared privately; the final locked commit transitions pending capacity into committed ownership and disarms the reservation, without further fallible production work. Native Vec storage is actually dropped before its global capacity is released. A leaked guard remains charged; an observed closed job with leaked guards latches conservative unavailable health, valid diagnostic counters remain readable, and poisoned or inconsistent state is not shown as trustworthy. This is logical accounting, not a physical OOM guarantee.

## Metadata and observed headroom

Metadata quote = actual target slot table byte lengths + fixed logical shell allowance 4096 + configured owner slots × 256 logical owner-Arc shell allowance. The quote is checked against the finite metadata and full observed initial headroom before allocating. The fixed shell and per-owner role bounds are checked against compiled target layouts; context and owner allocation headers are logical allowances, not a measured heap, allocator or RSS commitment. For the independently tested cloud target, fixed role bound 3192 ≤ 4096 and owner role 88 ≤ 256. A two-owner example table byte costs 320 + 64 + 384 + 288, total metadata quote 5664.

Observed adaptive epoch differs from project numerical resident capacity. The initial materialized observation charge counts only allocated tables and the fixed role allowance, not future owners. Each prospective owner reserves 256 shell bytes in observed additional headroom alongside the numeric buffer request. Actual native numeric capacity is accounted independently before initialization; owner shell pending becomes materialized immediately before private Arc creation. If cancellation happens before that, pending shell is released; after actual owner preparation/drop, the old observation cannot prove OS memory reclaimed. Cumulative observed charges remain, even for repeated reuse of a slot, while actual deallocation returns project/job logical numeric resident capacity. The launch scope intentionally does not refresh a stale observation. Resource pressure becomes an explicit refusal, not an automatic fallback to looser limits or a guessed physical free-memory number.

## Independent actual evidence

Independent public reference tests passed in optimized standalone Rust: 7 ledger groups and 2 existing policy groups; the seven ledger scenarios compare complete actual public snapshots and errors against the independently frozen expected transitions. Nine nominal actual allocation cases include a 1 MiB zeroed carrier and repeated zero-byte owners under an observed shell budget that permits two exact owner creations, then correctly refuses the third even after previous owners drop.

Independent actual resource validation passed 8/8 in the pinned optimized fat-LTO standalone configuration. It covers all 46 frozen controls and two supplemental concurrent logical worker/disk cases, using actual reserve/capacity, pointer and drop observers, paid-before-write checks, pending owner rollback, explicit capacity-excess pressure, cancellation across actual allocation/commit, slot-generation exhaustion, shared alias integrity and concurrent worker/disk/work/buffer admission. The controlled poison test is intentionally caught. Test observers and capacity-extra hooks are private and compiled only under tests; actual accepted capacity always comes from a native Vec, never a fabricated success. Neither the independently checked byte buffer nor its resource logic is an implemented large numerical-array feature, OS profiler or performance comparison.

Reproduce the public synthetic regression and the private-test-only resource probes:
```bash
cargo fmt --all --check
cargo clippy --locked --offline --features runtime-resource-context-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-resource-context-experimental
cargo test --locked --offline --release --features runtime-resource-context-experimental --lib public_policy_independent_
cargo test --locked --offline --release --features runtime-resource-context-experimental --lib public_ledger_
cargo test --locked --offline --release --features runtime-resource-context-experimental --lib ledger_resource_public
```

Final Linux integration passed strict fmt/Clippy, all 750 feature tests (0 failed, 2 ignored), and actual optimized policy 2/2, ledger 7/7 and resource 8/8. All 16 incumbent optimized artifacts plus separately tracked C2 and sparse 01c optimized executables (18 total) regenerated byte-identical. Old raw17/host/max, dispatcher markers, default quality 49/49 acceptance and real WASM/Node passed, together with earlier C2 and sparse numerical/structural/resource tests. Published [08635e5](https://github.com/yuchenmax88-wq/rust-matlab/commit/08635e54e056e7bd4860fa123f1204e348cba7eb) passed both [standard](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52300750933) and [opt-in](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52300750901) Linux/Windows CI workflows. Downloadable RC unchanged.

The next stages add COW and observation refresh under comparable ownership and accounting gates, then real platform resource observations, native array/sparse carrier integration and numerical kernel migration.

## 中文说明

统一资源账本的首片已经实现真实的不可变字节缓冲区。它先解析资源策略，再以明确可配置的元数据槽位、真实容量、项目总预算和任务预算进行共享核算。多个任务可以共享实际所有者，项目按全物理容量计一次；每任务对同一所有者的重复 pin 不重复计价。真实释放先释放原生 Vec，再返还逻辑数值容量。失败/取消不会产生未完成的可用输出，已有所有者仍有效，已支付工作量不能凭空退款。锁内不分配原生数值缓冲，不调用用户回调。

固定上下文逻辑元数据4096，此外每个配置所有者槽预估256字节 Arc 角色容量，单独计入元数据和观测准入。实际观测累计额度先计真实建立的表与上下文，再按实际每次创建所有者计量，而不是因为复用槽位就当以前的物理内存一定已经被操作系统回收。用户总预算和观测额外余量始终彼此独立；当前初片没有硬件探测、观测刷新或实际磁盘操作，不承诺操作系统绝不会 OOM。

独立公共接口实际 7 组新账本测试和 2 组旧策略测试全部通过，含真实 1 MiB 字节缓冲和零字节所有者重复创建的元数据预算控制。独立资源优化 fat-LTO 测试 **8/8**，覆盖 46 个冻结案例及两个额外真实并发 worker/磁盘逻辑租约控制；原生实际分配、付款先于写入、取消和回滚、共享所有权、实际释放、超额分配及并发核对通过。最终 Linux 严格格式、Clippy 与 750 项完整功能测试（0 失败、2 忽略）通过，公开优化策略2/2、账本7/7、资源8/8。旧16项构建及独立 C2、稀疏 01c 优化构建共18项逐字节一致，旧原始输出、默认49/49、真实 WASM/Node 通过；已发布 08635e5 的 Linux/Windows 标准及可选 CI 工作流全绿，下载 RC 不变。该结果验证的是资源账本与字节所有权，不是千万阶数值矩阵，也不是 MATLAB 性能优势。接下来继续 COW、观测刷新与真实 Value/数值内核迁移。
