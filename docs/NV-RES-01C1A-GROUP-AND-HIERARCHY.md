# NV-RES-01c.1a and 01a3a1: native group transaction and Linux hierarchy

These are separate experimental infrastructure checkpoints, not a new sparse solver, a formal release or a MATLAB benchmark. They build on the same explicit finite resource ledger that already proved genuine million- and ten-million-order generic CSC SpMV. No default numerical limit changes here and no additional numerical claim is inferred from resource-mechanism tests.

## 01c.1a — one atomic heterogeneous native allocation group

An internal fixed algorithm-role prototype groups one scratch U32 buffer and two final native U64/F64 buffers. The role count is a private algorithm shape, not a dimension or fill limit, and no external allocator, arbitrary public group API or alternate numerical computation is introduced. A single lock preflights reservation/owner/pin slots, individual contiguous representation, aggregate native capacity (wide arithmetic), project and job limits, observed additional headroom including the two owner shells, and work. All requested slots are installed together or none. Raw native buffers are allocated in deterministic role order, actual capacities are inspected and accepted before any writes; overcapacity must pass the same aggregate budgets.

Each actual element is initialized once using a prepaid work allowance; numeric allocation and work are not represented by fabricated rows or fake allocations. Physical scratch storage drops before the corresponding logical reservation is released. Both final owner shells are prepared, and the two final owners/pins become live together under one lock after validation of every provisional record. A late invalid record refuses the entire commit. Failure/cancellation drops all provisional native buffers and pending shells before releasing scalar reservations, preserves prior owners, and retains already paid work and accepted observed-epoch charges. No partial output or automatic retry.

Independent actual V: four new groups, complete optimized standalone 81 passed / 0 failed / 6 named large ignored. Independent actual R: eight groups, complete fat-LTO standalone 84/0/6, strict lint, 21 tiny cancellation cuts and boundary W1025, native overcapacity, pressure and retained owner, late commit corruption, slot generation and concurrent admission. The actual normal fixture uses scratch=5, indices=3, values=2, requested native 60 B, W=10, and group pending 60 then 40 then atomic commit40. Actual excess cases reject at caps87/103 before writes. Original project-cap100 refusal precedes the independently reachable observed-headroom refusal. Static logical metadata proofs admission3376/native3768/commit3536 ≤4096, native owner88 ≤256; these are not measured process RSS. Existing byte, F64, U64, CSC and SpMV contracts are retained. Scope remains internal: no group API, symbolic plan, LLᵀ or large-system solve is exposed.

## 01a3a1 — read-only Linux full visible cgroup-v2 hierarchy

The additive opt-in `probe_linux_observation_hierarchy_v1` preserves the original partial observation API and adds a strict full visible-root cgroup v2 domain resolver. It verifies membership/mount ancestry and identity, the fixed bounded proc/control-file reads, actual ancestor memory and CPU controls, effective process/thread affinity and observation consistency on a second pass. Hidden/nonroot/incomplete/ambiguous/changed, malformed or unsupported paths are explicitly unknown; no assumption that the host or an omitted ancestor is unlimited. All values are advisory snapshots in caller scratch, not OS reservations, privileges, freshness attestations or allocation guarantees. Disk remains unknown; non-Linux is explicitly unsupported. An actual observation with missing required facts cannot authorize adaptive admission. The existing pure resolver and mock refresh do not turn an arbitrary caller fact into trusted live OS admission.

Independent verification: frozen literal synthetic 87/87, 203/203 actual source-operation cancellation events and parser/operation-order tests. Full synthetic hierarchy success is not actual hardware evidence. The actual cloud has no visible cgroup-v2 mount, so process-group/workers remain Unknown with IncompleteHierarchy. Strict Linux optimized and Clippy, WASM compilation, original a0 regression and existing real read-only probe tests passed. A future owned quiescent capture/admission boundary must internally obtain and use a complete tuple and reject stale/incomplete facts, with explicit project ceilings, no duplicate retained-owner debit and no fallback. No true complete-host positive adaptive admission has yet been demonstrated.

## Integrated Linux validation

Final combined feature suite 833 passed / 0 failed / 8 ignored (large tests remain separately supervised), strict Clippy and formatting passed; the group V4/R8, hierarchy4 and actual Linux hierarchy2 optimized tests all passed. The real cloud observation recorded no visible cgroup2 mount, physical availability was a sampled fact, and group/workers were Unknown (IncompleteHierarchy), so adaptive policy refused correctly. No positive full-hierarchy claim follows. Cross-platform CI is an independent gate.

## Reproduction

```bash
cargo fmt --all --check
cargo clippy --locked --offline --features runtime-scalable-value-experimental,runtime-linux-resource-observation-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-scalable-value-experimental,runtime-linux-resource-observation-experimental
python -I -B validation/runtime-native-group-v1-reference.py > group-reference.rs
cmp group-reference.rs src/resource_context_v1/ledger_v1/group-reference-table.rs
python -I -B tools/nv-res-01a3a1/generate_fixtures.py hierarchy-fixtures.json
cmp hierarchy-fixtures.json tools/nv-res-01a3a1/fixtures.json
python -I -B tools/nv-res-01a3a1/render_cases.py hierarchy-fixtures.json hierarchy-cases.rs
cmp hierarchy-cases.rs src/resource_context_v1/linux_observation_v1/linux/hierarchy_v1/cases.rs
cargo test --locked --offline --release --features runtime-scalable-value-experimental,runtime-linux-resource-observation-experimental --lib group_reference_tests
cargo test --locked --offline --release --features runtime-scalable-value-experimental,runtime-linux-resource-observation-experimental --lib group_resource_public
# Linux only:
cargo test --locked --offline --release --features runtime-scalable-value-experimental,runtime-linux-resource-observation-experimental --lib independent_hierarchy
cargo test --locked --offline --release --features runtime-scalable-value-experimental,runtime-linux-resource-observation-experimental --test nv_res_01a3a1_hierarchy
```

The large native vector/CSC/SpMV tests remain ignored by default and are separately supervised. Do not count them as ordinary CI tests.

## 中文说明

**01c.1a 原子原生内存组**：内部三角色事务（U32 临时、U64 和 F64 两个最终所有者），统一资源账本一次原子预留全部槽位、实际原生容量、项目/任务/观测余量与计算量；真实容量超出预期必须追加准入，全部通过后才能写入。临时内存物理释放后才释放逻辑计价；两个最终所有者及 pin 在同一锁内共同提交。失败/取消先回收全部未提交原生存储和壳，保留原数据、已授权工作和观测 epoch 计费，不产生半成品。独立 V 四组、整体81/0/6，独立 R 八组、整体84/0/6（忽略均为既有大型测试），实际内存超额、取消、并发、代际、末端不一致、旧所有者保留和压力恢复均已核对。标准用例实际60B/W10，临时释放后40B、原子提交40B。静态逻辑角色3376/3768/3536≤4096，单所有者88≤256，不等于系统 RSS。仅是内部机制，不是新公开 API 或千万阶求解。

**01a3a1 Linux 可见完整层级探测**：在独立可选模块扩展严格可见根 cgroup v2 domain 层级，检查所有可见祖先内存/CPU、进程/线程归属及亲和性、挂载身份、固定有界读取和两次一致性。87/87 冻结合成用例和203/203读取取消点独立通过。云端实际没有可见 cgroup v2 挂载，组/线程上限仍明确 Unknown/IncompleteHierarchy；磁盘 Unknown。合成完整层级不能当成真实硬件自动准入。下一步由静止、独占的任务准入入口内部采样完整真实事实并明确拒绝过期、不完整或不支持的观测，仍须遵守项目有限预算，不自动降级为无限。

Linux 最终组合门禁833/0/8，严格 Clippy/格式通过；优化组 V4/R8、层级4、实际 Linux 层级2均通过，跨平台 CI 为独立验收。

下一步分阶段扩展同一事务为符号分析真实所需的角色，再共享符号遍历、数值分解和求解；不会为对角矩阵单写另一套求解器。对比 MATLAB 尚无同机同精度证据；RC 下载版不变。
