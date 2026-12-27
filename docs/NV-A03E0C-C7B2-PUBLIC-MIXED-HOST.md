# C7b2 · Opt-in typed mixed Rust host v1

[中文说明](#中文说明) · [Working example](../examples/typed_mixed_host.rs) · [C7a2 immutable admission](NV-A03E0C-C7A2-SEALED-REPLAY.md) · [C7b1 optional recording](NV-A03E0C-C7B1-OPTIONAL-RECORDING.md)

**Status:** experimental, non-default public Rust API. This is the first bounded mixed-control host interface using the shared native compiler and execution engine. It is not a new script language or CLI format, a persisted IR loader, full MATLAB/Simulink compatibility, a stable release, or a speed benchmark. The existing default and runtime-foundation-only features do not acquire new public runtime capabilities.

## Run the actual public example

```sh
cargo run --locked --offline --release --features runtime-mixed-host-experimental --example typed_mixed_host
```

A Rust library caller enables `runtime-mixed-host-experimental` and imports `ruat::runtime_experimental::host::mixed_v1`. The example compiles caller-constructed programs and actually transfers a dense result from the existing sparse stage into mixed execution, then directly into the existing repetition host.

## Public interface and scope

- `MixedBuilderV1`, `MixedSequenceV1`, `MixedPieceV1`, `MixedDefinitionV1`: consuming bounded typed construction. Borrowed ASCII numeric fragments are retained exactly (up to 4,096 combined bytes including synthetic separators); the existing lexer/parser and native numerical issuer are used.
- `VerifiedMixedPlanV1`: an opaque, shareable immutable plan, with read-only request identity, source digest, structural seal and production price identity. It supports repeated jobs with different actual bindings without recompilation, reconstructing graphs, computing closure or rebuilding static prices. The static quote for a hypothetical ingress backing size is algebra, not actual validation.
- `execute(values, limits, cancel)`: one total logical work cap, actual resident/payload caps, and an atomic cancellation flag. Input preparation uses existing `Handle` and `InputSpec`. Runtime cancellation is cooperative at the same existing probe points; compile cancellation is checked before and after bounded compile, not promised during parsing. Failure never returns partial output bindings or success receipts.
- `MixedResultV1` moves the original staged binding map into the result, with bounded read-only/move access and a scalar receipt. Direct handoff of selected handles to existing typed consumers retains numeric backing rather than serializing or copying payloads. The receipt carries actual ingress, unique owner count, numerical/control work evidence, capacity and census. Independent transactions are not a single pipeline-wide atomic transaction.

The currently qualified profile is native finite rank-2 F64 dense input (owned or admissible column view), existing operators, one first-order bounded repeat/conditional/direct call with MAX≤64 and existing compiler structural caps. It is not arbitrary source-language execution, arbitrary dimensionality, recursion, or universal model import.

## Separate fixed logical compile and production job pricing

Compile policy is determined from bounded registered source bytes and fixed structural ceilings before ordinary lex/parse. The immutable sealed plan retains the original structural identity and a separate versioned production-price witness. The price is a canonical 450-byte message (versioned domain/profile, structural digest and 49 fixed little-endian scalar fields); it is not compared to caller input text or returned from a mutable raw loader.

Price units are conservative logical accounting, **not CPU cycles, wall time, allocator size or process RSS**. The compile price and actual static counts are separately inspectable. On a job, admission work includes declared input validation, fixed ledger and count work, current source/region/structural/price proof cost and bounded metadata. Execution work includes reserved control and numeric operations, actual layout/census, dispatch/edge/transition/probe and result metadata. Potential work is fixed by the declared bounded plan; actual full underlying physical backing byte union `I=ingress_bytes` (with `F=ingress_unique_roots` counting distinct owners) is obtained from the bound inputs and is not deduplicated by numeric equality.

The public job quote is `B=I+G`, `W=Wa+We`, `P=I+Pzero`, `R=0`. G is statically reserved potential numeric generation; Pzero includes bounded logical metadata and returned handle-map/receipt reservation, not optional recording. No serialization is done, so response bytes are zero. The existing maximum ceilings are 8 MiB numeric backing, 200M logical work units, 16 MiB logical payload and 2 MiB response cap. These are scoped first-profile policy bounds, not a claim that arbitrary jobs below them can run. The separate bounded compile policy has a 128M logical work/16 MiB payload ceiling. Other original structural/shape guards still apply.

Entry cancellation and option checks precede the early admission-work check (a too-small total W refuses before value binding/scanning). After actual binding and count checks, B/W/P/R and mandatory control bounds are assessed in order. Current source and numeric fingerprints, original witnesses, original structural proof and current/original production price proof precede driver entry. The historical C6 evidence pricing remains a separately verified internal test route, not a second user budget.

Verified public examples (MAX2, same typed source and declared shape/caps; bytes are logical or underlying numeric-capacity units):

| Shape | Binding | B | Wa | We | W | P | R |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| m=3 | Distinct owned input backings (including N/Z) | 136 | 153200 | 55103 | 208303 | 10432 | 0 |
| m=3 | Shared N/Z scalar backing | 128 | 153200 | 55103 | 208303 | 10424 | 0 |
| m=3 | Distinct full column-view parent | 160 | 153200 | 55103 | 208303 | 10456 | 0 |
| m=128 | Distinct owned input backings (including N/Z) | 4136 | 153450 | 68478 | 221928 | 37432 | 0 |
| m=128 | Shared N/Z scalar backing | 4128 | 153450 | 68478 | 221928 | 37424 | 0 |
| m=128 | Distinct full column-view parent | 5160 | 153450 | 68478 | 221928 | 38456 | 0 |

This demonstrates I-sensitive actual backing without silently changing the reserved work. The fixed compile price for this 53-byte tape is W=48,080,256 and P=1,034,880 logical units. The two public price digests are fixed from independent prior reference metadata, not candidate output: m=3 `5d2bcdbb11c0acda54edde783c6bba9eedd89bafc430c5aae9eae5dabac9d888`; m=128 `0d766859a2bd29840fa7e51146327a5259c5f58b02db15d24227fda1ec200940`.

## Actual independent verification and interoperability

The independent optimized external integration test exercised the real exported API in a non-test library build: four tests, 20 numerical jobs including two correct late nonfinite arithmetic refusals with original origin and recovery, 17 cap/atomic and recovery controls, and seven compile refusals. All 49 production fields and the exact price IDs for m=3 and m=128 match independently frozen old metadata and numerical expectations. Separate test-only actual entry instrumentation proved the shared two-call ALT witness's replay feeds exactly 20,441 hash-message bytes and 441 compression blocks, one binder, one current region/source and outer structural check, one current production-price check and one actual driver; six numeric regions, 17 mandatory liveness cuts, zero optional recording entries. Early insufficient admission work produces no binder scan/hash/driver; insufficient total work follows actual binding scans with no proof or driver; entry atomic cancellation does not execute the numerical route.

The real sparse stage produces `[-3,28,+0]`, directly hands the dense Handle to mixed execution which produces `[-0.75,7,+0]`, and then the existing repetition consumer produces `[-0.375,3.5,+0]`; a zero-count consumer returns identity. Saved/Initial bindings preserve the upstream handle and backing identity; copy counters verify zero input/frame handoff copying. Each stage is a distinct actual transaction.

```sh
cargo clippy --locked --offline --features runtime-mixed-host-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-mixed-host-experimental
cargo run --locked --offline --release --features runtime-mixed-host-experimental --example typed_mixed_host
```

On Linux the exact corrected source passed strict new-feature all-target Clippy and the complete new-feature suite: 815 passed, zero failures and two ignored. The actual optimized public example printed both independently frozen price IDs and `sparse-mixed-repeat=passed`. Independent release integration and direct-entry verification were repeated after the line-stability correction; all expected results and observed markers remained unchanged. Separate Linux/Windows opt-in CI jobs are configured; Windows execution is not counted as observed until the remote jobs complete.

The initial legacy artifact gate was held when one old executable differed only in build identity and two source-location bytes after condition attributes were reformatted. Equivalent single-line conditions restored original locations without changing method bodies or relaxing the artifact comparison. On the corrected exact source, the old default (733 tests) and runtime-foundation-only (810 tests) Linux configurations passed twice, with zero failures and two ignored in each configuration, plus 49/49 numerical acceptance and real offline WASM/Node FFT comparison (8,074 bit components). All seven prior release artifacts were byte-identical, and 17 old raw CLI responses, the rebuilt typed host, and the 131,072-byte source limit boundary matched exactly. C7b1 recorder/quiet, C7a2 sealed admission, C7a1 builder, the C6b/C6c mixed execution and older 1,447-job actual evidence regressions were also repeated on the corrected source with exact results. No expected numerical or binary output was relaxed.

The public commands reproduce the checked-in tests and example. The independent held-out reference, direct actual entry counters and raw trace comparisons use separate verification harnesses. No comparison to MATLAB or speedup claim is made. C7c expands actual cross-stage caller/size coverage and matched observer-free timing/memory measurement before broader claims.

## 中文说明

C7b2 首次开放**独立可选的 Rust 类型化宿主接口**，功能开关 `runtime-mixed-host-experimental`，入口 `ruat::runtime_experimental::host::mixed_v1`。上方命令可实际运行公开示例。默认和旧实验构建不新增公开能力；不是新文本语法、CLI、持久化 IR、完整 MATLAB 兼容或正式版本。

调用者通过消费式 Builder 构造数值片段、受限条件/循环/直接函数，原有共享编译器实际签发不可变计划。计划可重绑输入重复执行，无重新解析、构图、求闭合或计算静态报价。公开 `Handle`/`InputSpec` 和已有类型化宿主互通；结果保留原有绑定，输出原生 Handle 可以直接传递。AtomicBool 在已有实际执行探针处协作取消；编译只承诺有界编译前后检查。失败没有部分输出或成功收据。当前仅已验证 rank2 有限 F64 稠密值、已有数值操作和首个有界一阶控制轮廓，MAX≤64，不是任意语言、N-D、递归或通用仿真能力。

**生产报价独立。** 编译前按源码和结构上限计算有界固定报价；作业采用独立 49 字段、450 字节的版本化价格见证，绑定原结构封存。实际准入先检查取消和参数，再做 Wa 最低预算检查（过低拒绝发生在绑定扫描前）；真实输入/计数及底层容量核算后，依次检查 B/W/P/R 与强制控制限制，再校验当前和原始见证，才执行数值核。B=I+G；W=Wa+We；P=I+静态逻辑部分；R=0（无序列化，结果 Handle/收据元数据已经计入 P）。I 是实际去重的全底层字节容量，F 是独立底层拥有者的数量，不按数值相等去重。Wa 是准入、证明校验等逻辑工作，We 为已声明有界路径的数值、调度、容量等工作。生产价格不是 CPU 时间、进程内存 RSS 或旧 C6 测试记录价格；既有 C6 证据仍独立验证。上方表格为已验证 m3/m128、MAX2 的实际输入共享/视图变化示例，工作额度不变，底层 B/P 按真实容量变化。

**实际独立验收。** 正式导出接口在优化 Release 的非测试库上 4/4，20 组数值算例（含 2 个正确的晚期非有限拒绝与恢复）、17 项资源与取消恢复控制、7 项编译拒绝。m3/m128 的全部 49 个价格字段和价格 ID 均与独立冻结预期一致。真实内部入口计数独立验证在该公开两次函数调用样例中，重放的 SHA 消息为 20,441 字节及 441 压缩块、一次真实绑定和证明/驱动、6 个数值区域及 17 次强制容量采样，记录专用入口为零。低于准入额度在绑定前拒绝；低于总额度在实际扫描后、证明与数值执行前拒绝；入口取消不调用数值驱动。

**跨阶段真链路。** 既有稀疏计算得到 [-3,28,+0]，原 Handle 不序列化直交混合控制，得到 [-0.75,7,+0]；再交给已有重复执行器得到 [-0.375,3.5,+0]，零次重复则保持身份。Saved/Initial 保有上游 Handle 和底层拥有者，实际复制计数核验交接零数值输入/帧复制；三个阶段各自独立提交，不声称整体事务。

Linux 实际修正后的精确源码通过新特性全目标严格 Clippy 与完整 815 项测试，零失败、2 忽略；真实 Release 示例输出两个独立冻结价格 ID 及 `sparse-mixed-repeat=passed`。源码行号修正后独立 Release 和实际入口测试全部重跑相符。新增 Linux/Windows 独立可选 CI，Windows 结果需等远端任务实际完成后才可宣称。

初次旧版门禁发现一个程序仅因条件编译换行后源码位置变化而出现构建身份和两个源码位置字节差异，因此暂缓。通过恢复单行等价条件，不更改方法逻辑、不放宽二进制比对。修正后的精确源码两次 Linux 完整构建通过：默认 733、旧实验 810 项测试，各零失败、2 忽略；49/49 数值验收、实际离线 WASM/Node FFT 8,074 位分量相符，旧 7 个发行产物逐字节一致。17 组旧 CLI 原始响应、独立宿主、131,072 字节原始输入边界也一致。C7b1、C7a2、C7a1、C6b/C6c 及早期 1,447 次任务真实回归均在修正源码上重跑一致，不修改任何冻结预期。

公开代码能运行上述检查和示例，独立保留算例、实际入口计数和原始轨迹另有隔离验证程序。尚未声称比 MATLAB 更快或更省内存；后续 C7c 扩大真实规模与组合对照，并使用同构建、同精度测量。

**Subsequent CI confirmation (2026-12-28):** all ten jobs completed successfully for the exact published C7b2 commit [75d3d85](https://github.com/yuchenmax88-wq/rust-matlab/commit/75d3d850eaa0767aff4c234431b30c421f12cbda), including the new mixed-host example on Linux and Windows. [Default](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52135227467) · [Opt-in](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52135227466). [C7c actual scale and compile reuse](NV-A03E0C-C7C-SCALE-AND-REUSE.md) now verifies the same production API over larger vectors and separately measured timing.

**后续 CI 确认（2026-12-28）：** 精确公开提交 [75d3d85](https://github.com/yuchenmax88-wq/rust-matlab/commit/75d3d850eaa0767aff4c234431b30c421f12cbda) 的十项 Linux/Windows GitHub CI 已全部通过，包括双平台混合宿主示例。[C7c 实际规模与复用计时](NV-A03E0C-C7C-SCALE-AND-REUSE.md#中文说明) 在相同生产接口上完成了更大元素规模的验收。
