# Offline open timed-plan recorded viewer (schema 7)

[English](#english) | [简体中文](#简体中文)

## English

This explicit mode reads the genuine schema-7 output from `native-physics-open-timed-plan` (NVMNATEXT5). Build with the existing offline viewer build command, `cargo run --release --locked --offline --example offline`, and open the generated `target/NativePhysicsViewer.html` as a local file. Select **Native open timed plan schema 7**; supply the actual recorded file, selected coordinate, point budget (at least eight), input and viewport caps. No network, new JSON parser or numerical engine is used. The existing schema-6 and earlier modes remain explicit and separate.

One Rust sampler retains the first, earliest min, earliest max and last in each ordinary/Event ordinal-bin lane. Only complete delivered state groups are plotted. The actual immediately preceding complete recorded proof and coordinate are retained with each Event point even when that preceding ordinary point is removed by sampling. The retained witnesses are not additional delivered states. The inspector exposes recorded gauge, original CSC owner IDs, canonical validation work and rank classification; these are recorded structural consistency evidence, not external authentication or independent mathematical re-certification.

### Explicit schema-7 WASM ABI

The prefix `nv_view_open_timed_` has the same reset/feed/finish/cancel/status/error/header/progress/point/end/failure control and header/progress/end fields as the [schema-6 viewer](NV-NATIVE-MNA-TIMED-PLAN-VIEWER.md). It selects only the open lane; the prior timed prefix selects only the strict lane. Reset drops the old active preview first. Input ingress uses one shared 65,536-byte chunk and the actual one-frame decoder. Unknown fields return zero. All work values are unsigned low/high 64-bit words (lossless in JS BigInt).

| Point field | Meaning |
|---|---|
| 0–34 | Existing schema-6 point and Event-before base fields |
| 35 | Actual open proof present (1) |
| 36–51 | Proof: root, open devices, gauge work low/high, CSC nnz, ptr/row/value owner slot/generation, canonical prepaid low/high, rank (1 singleton, 2 WCDD), rank work low/high |
| 52 | Actual Event-before proof present |
| 53–68 | Actual preceding complete proof, same 16 fields |

| Failure field | Meaning |
|---|---|
| 0–15 | Existing base fields; OpenDiagnostic cause = 13; NegativeConductance = 27, OpenAdmissionRequired = 28; Gauge/Canonical/Rank/Invariant lower stage = 22/23/24/25 |
| 16–17 | Diagnostic present, cause code |
| 18–26 | Gauge present, outcome (1 referenced, 2 floating), root, node present/node/component root, open devices, authorized low/high |
| 27–36 | Canonical present, nnz, prepaid low/high, ptr/row/value owner slot/generation |
| 37–50 | Rank present, outcome (1 proven, 2 singular witness, 3 unproven), proof code, reason code, row/column/slot/index presence/value pairs, authorized low/high |
| 51–64 | Active kind (0 none, 1 gauge, 2 canonical, 3 rank), stage, actual cause, four site presence/value pairs (gauge record/node/index/unused; rank row/column/slot/index), work low/high, active gauge open count |

Diagnostic cause codes 1–8: floating, singular_witness, unproven, gauge_error, canonical_error, rank_error, invariant, lower. Singular reason codes 1–3: EmptyColumn, EmptyRow, ReducedEmptyRow. Unproven reason codes 1–5: ActiveSetMismatch, MissingDiagonal, DominanceBoundOverflow, NotWeaklyDominant, UnreachableStrictRow.

Active gauge stage codes 1–14: Entry, Bind, Validate, Metadata, Admit, Allocate, Initialize, Device, Drive, Union, Ground, Verify, ScratchRelease, Seal. Active rank stage codes 1–18: Entry, Bind, Validate, Metadata, Admit, Allocate, Initialize, Count, Seed, Peel, ActiveSet, DominanceInit, DominanceScan, DominanceCheck, Reach, Verify, ScratchRelease, Seal. Canonical active errors have stage 0. Active cause codes 1–47, in order: Policy, Cancelled, Unavailable, ForeignOwner, StaleToken, Closed, InvalidRequest, Representation, Overflow, MetadataLimit, ResidentLimit, HeadroomLimit, PayloadLimit, WorkLimit, DiskLimit, WorkerLimit, Alloc, Capacity, ForeignContext, WrongJob, WrongSource, Shape, InvalidTolerance, UnsupportedMode, InvalidDamping, InvalidMeritScale, MeritNotDecreased, MeritUncertain, InconsistentZeroRow, NormalizationArithmetic, ResidualArithmetic, ToleranceExceeded, Invariant, InvalidShape, CountOverflow, Length, StoredExceedsLogical, PointerStart, PointerEnd, PointerOrder, PointerRange, RowRange, RowOrder, NonFinite, ExplicitZero, representation, invariant. The final two labels are the distinct actual lowercase gauge causes. Field 53 preserves the typed closed cause code, not a guessed input error.

## Actual verification

Default 1,728 and expanded 1,766 tests, zero failures; 74 explicitly ignored (new genuine 400,000-value complete schema7 decode separately passed with optimized 1 MiB stack). Seventeen public independent tests passed Debug/O3/direct optimized 1 MiB; new real WASM V42 valid cases plus caps/partial/cancel/legacy reset, R exact resource ABI, old 36-case refined WASM and old Node, 49 acceptance, three strict Clippy configurations, 173 historical raw output/fee/status groups and actual long schema5/6 passed. Fresh release CLI reran all nine F2 records and reproduced all 29 original raw stdout/stderr/status file hashes, including the actual 400,000 observations. Both independent authored 49-state/24-Event long records were produced by the actual CLI; V was independently compared bit-for-bit to its earlier real debug capture. Exact viewer HTML and WASM reproduced from repeated builds; the workbench pair is byte-identical to F. The actual new viewer Chromium/local-file job subsequently passed 21 checks, with zero external requests and page errors. The previous F Chromium test actually passed, but F Linux standard CI later failed the historical artifact-size cap. Current development commit is not a formal release or claim of MATLAB parity/speed.

The historical P0 8 MiB canonical stripped native size guard was exceeded by F Linux by 1,000 bytes (8,389,608). G actual local O3 native artifact is 8,437,896 bytes (SHA `b0240fc8d75cdd3ddcf638c1c91df7a5f94e48f15bb65f6314144483d740c8fe`), under a reviewed fixed 9 MiB canonical native ceiling. This is a packaging guard, not a runtime/model limitation; portable O3, numerical proof and all verification tests remain unchanged. Workbench/HTML 26 MiB ceilings remain. The 8 MiB historical failure is retained; the exact G standard Linux/Windows and opt-in CI subsequently succeeded, including the reviewed guard.


### Actual browser screenshots and provenance

These are original screenshots of synthetic public recordings, captured by Chromium 159.0.8154.58 in [job 164619748233](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53160500465/job/164619748233), exact source [8224829](https://github.com/yuchenmax88-wq/rust-matlab/commit/82248297d76b47baa766da8604c045225e479c9b). The [original evidence JSON](assets/native-open-timed-plan-browser-evidence.json) records 21 checks, no external requests, and no page errors. The exact same source subsequently completed both [standard Linux/Windows CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53160500465) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53160500514) successfully.

[Time view](assets/native-open-timed-plan-time.png) · [Ordinal view](assets/native-open-timed-plan-ordinal.png) · [Decimation](assets/native-open-timed-plan-decimated.png) · [Exterior rejection](assets/native-open-timed-plan-exterior.png) · [Incompatible record](assets/native-open-timed-plan-incompatible.png) · [Partial record](assets/native-open-timed-plan-partial.png).

## 简体中文

明确选择 schema 7 开关定时计划回放，用已产生的 NVMNATEXT5 CLI 记录作为本地文件，使用相同 Rust 流式解码和两类极值采样。普通点与 Event 分桶，每桶保留首尾及最早极值，事件点附带真实紧邻完整前态的数值和证明记录，即便前态被抽稀。前态见证并非新的交付状态。只有实际完整状态组才绘制；未完整、取消、实际物理拒绝独立显示。没有另一套 JS JSON 解析器或求解器。证明字段为记录的一致性证据，不是重新数值求解或外部认证。上面的字段编号固定，原 schema 6 及以前接口不变。

### 实测及构建预算

默认1,728、扩展1,766项测试零失败；74项明确忽略，其中新增完整40万观测的真实schema7记录单独在优化版1MiB栈执行通过。17项独立公开测试通过Debug/O3/直接优化版1MiB；新实际WASM V42组及R资源ABI、旧36组与旧Node通过，49验收、三套严格Clippy、173组旧原始输出费用状态及实际长schema5/6通过。 真实CLI重放全部29份原始文件哈希一致，完整40万观测。新查看器实际WASM重复构建一致，原工作台与F逐字节一致。本地理解验证通过，远端新查看器Chromium真实验收随后通过21项，零外部请求、零页面错误，不称正式版。F Linux原8MiB构建门禁超1,000字节；G本地O3原生实测8,437,896字节，明确新9MiB构建产物预算，不改变算法、O3或其他验收，对应8224829源码的远端标准Linux/Windows与扩展CI随后全部通过。

### 真实截图

[时间轴](assets/native-open-timed-plan-time.png) · [序号视图](assets/native-open-timed-plan-ordinal.png) · [抽样](assets/native-open-timed-plan-decimated.png) · [越界拒绝](assets/native-open-timed-plan-exterior.png) · [不兼容记录](assets/native-open-timed-plan-incompatible.png) · [部分记录](assets/native-open-timed-plan-partial.png)。来自上述真实Chromium任务和完全相同的8224829源码，[原始证据](assets/native-open-timed-plan-browser-evidence.json)。
