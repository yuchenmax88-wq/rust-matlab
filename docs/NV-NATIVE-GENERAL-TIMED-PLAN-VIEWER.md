# Native schema8 recorded general timed-plan preview and viewer (N6a7d1)

The next-generation general MNA solver's **recorded** schema8 output can be processed by the same bounded incremental Rust decoder and sampled preview used for the earlier schemas. This does not rerun or recertify the physical solution. The native preview and WASM API are verified; the real Chromium UI gate is pending because the current cloud environment's browser executable is absent and the official Playwright download could not be reached. No new screenshot is claimed in this stage.

## Reproduce from current source

Build the offline application with `cargo run --locked --offline --example offline`. The generated `target/NativePhysicsViewer.html` is a standalone offline file. The new explicit `general-timed-plan` lane reads schema8 recordings and is separate from strict schema6 and open schema7. To produce a genuine small engineering recording:

```sh
cargo build --locked --offline --release --bin ruat
bash validation/native-general-timed-plan-preview-v/produce_long.sh "$PWD/target/release/ruat" "$PWD/target/general-long"
```

The input is a synthetic engineering V/G circuit with 49 complete accepted states, 24 same-time Events, two actual independently driven V/G programs, and exact independently computed reference values. The actual recording is in `validation/native-general-timed-plan-preview-v/fixtures/general_long.ndjson`. The viewer selects one observation coordinate and keeps at most the admitted point budget. It never represents an unfinished group as an accepted point.

## One parser and one sample store

`NativePhysicsGeneralTimedPlanPreviewV1` extends the existing generic PreviewCore, bounded 4096-byte line assembler and one sampler Vec. The viewport pays actual Vec capacity times the actual GeneralPoint size; a denied allocation leaves no delivered point storage even if the decoder has already accepted its Header. Ordinary/Event classes keep first/last/min/max within each ordinal bin, earliest exact ties, and monotone in-place compaction. The Event-before proof comes from the actual immediately preceding delivered point, even when that point did not survive compaction. The before marker is not an extra accepted state. Timestamp is the exact recorded timestamp, including signed zero, and ordinal distinguishes same-time left/right states.

The single Rust parser now retains one compact typed diagnostic leaf after full frame validation. Optional values preserve presence separately from numeric zero; raw f64 bits, checked exact ratio tuples, u128 work, independent outer/nested sites, source code and stage are never reconstituted from guessed/floating conversions. Partial proof, failure prefix, active detail, base failure and footer are distinct states. Queries borrow existing accepted/pending records rather than retain another advisory copy; progress reads once. Old schema6/7 layouts, role sums, ABI and raw output remain exact. Current schema8 named role envelope includes actual Detail return families and borrowed query maximum (not stack/RSS). No unbounded DOM or new JavaScript JSON parser. The new explicit `nv_view_general_timed_*` WASM V1 exports map fixed typed fields, unknown fields return zero with separate presence flags.

## Verified evidence and limits

- Real optimized producer long stream SHA256 `94795e6156d15ca14d63df441d4ce530a0d50a636bd1e187cd587e8e3fcc0d34`; identical mathematical oracle at every completed prefix with budgets 8, 9, 16 and 49 for node voltage and source current.
- 45 independently derived actual WASM cases, including 400,000 observations on a genuine 34.28 MB stream; the three selected indices each retain four states, not 400,000 plotted points.
- Independent resource tests cover ABI 77 typed leaf fields, exact old/new roles, real early/late malformed frames, partial accepted versus delivered versus retained, cancellation, viewport/input one-short, and strict/open/general reset. The old duplicate schema8 phase formula was replaced by the strictly expanded independent exact phase formula; the earlier functional tests and old schema6/7 roles are retained.
- Real local Chromium execution unavailable; the checked-in `native-general-viewer` CI job generates real producer files, runs the browser's file-input, time/ordinal proof and failure views, old→new→old reset, genuine partial/truncated error and deterministic second-slice cancellation, and uploads actual screenshots after checks. This is an outstanding gate, not an assertion that the graphical experience is validated.
- No new numerical solver, physical model, MATLAB parity or performance superiority claim. Same source is still a development foundation, not a formal v1.0 release.

### Full local gates

Default 1,860 and expanded 1,898 tests passed, zero failures; 86 explicitly ignored. Eight new focused tests (six public, two private exact role checks) passed Debug, optimized O3 and direct optimized 1 MiB; both explicitly supervised long tests passed optimized 1 MiB. Existing 400k observation decoder and earlier true sparse LU, MNA, driven, Event, timed Event, roster and Text6 scale gates passed. All 49 acceptance checks and three strict Clippy modes passed. Actual schema8 92 raw files and schema7 29 raw files were freshly generated byte-for-byte; 173 historical raw groups and long standard schema5/6 recordings passed. Canonical native executable 8,902,408 bytes, below 9 MiB; generated offline viewer and module SHA256 5f1901cdaf203bcff98da1f217d8a9251fb53a059fc2173bff086e817a0ecc38 and e5c57b919222d70623cd53ff6bbbf66d086a623351c1324d97466aa9561a5e8e. Previous N6a7c standard CI passed; the Windows scalable opt-in job cancelled after approximately 30 minutes twice. That job has a new 65-minute limit with no tests removed; new CI remains pending.

## 简体中文

本阶段为通用 MNA 求解器 schema8 **已记录结果**提供统一的 Rust 增量预览与 WASM 接口，不重新求解或认证物理结果。真实浏览器可执行文件在当前云端缺失，官方 Playwright 下载受限，因此 Chromium 界面验证和新截图仍待远端 CI 完成，本阶段不声称整个图形工作台已通过。

使用 `cargo run --locked --offline --example offline` 生成单文件 `target/NativePhysicsViewer.html`，主动选择 schema8 的 `general-timed-plan` 通道。`validation/native-general-timed-plan-preview-v/produce_long.sh` 使用实际 CLI 生成工程记录，49 个真实接受状态、24 次同刻 Event、两个实际独立驱动 V/G 的程序和独立数学参考值；不是手工伪造输出。

预览仅使用已有的单一 4096 字节增量解析器和一个采样 Vec，按照实际容量与硬件预算准入；按 ordinal 分桶独立保留普通和 Event 的首末极值、相等时取最早、原地单调压缩。事件前证明来自真实前一已交付点，即使该点已被压缩；不额外计入接受状态。未完成的证明、诊断前缀、活动原因、基础失败和最终记录分别表示。诊断一次解析、原子保留、借用查询；完整的 77 字段 ABI 不将空值与零值混淆，也不丢失原始浮点位、精确比例和 u128 工作量。旧 6/7 接口和记录保持原样。

实际 Node/WASM 已完成 45 项真实记录对照，包括真实 40 万观测流的三个选定索引，每个仅保留四个接受状态。独立资源测试包括真实错误帧、取消、容量差一字节、旧通道布局和新通道确切角色。旧 schema8 的重复尺寸公式由严格扩展的独立新角色公式替代，旧功能与 6/7 布局测试不删。当前云环境无法启动 Chromium，远端 CI 的真实文件输入、波形、诊断、取消和截图仍须通过。

默认 1,860、扩展 1,898 项测试零失败，86 项明确忽略。新增 6 项公开与 2 项精确角色专项通过 Debug/O3/直接优化版 1 MiB，两项监督运行的真实长程测试通过优化 1 MiB。既有 40 万观测解码、稀疏 LU、通用 MNA、动态驱动、Event、定时 Event、名单和 Text6 十万规模重复通过。49 项验收、三套严格 Clippy、重新生成 schema8 92 份与 schema7 29 份原始文件逐字节一致、173 组历史原始输出及长 schema5/6 均通过。原生构建产物 8,902,408 字节，低于 9 MiB。上轮标准 CI 成功，扩展 Windows 大规模任务两次约 30 分钟取消，本轮将同一任务限时延长至 65 分钟，不删测试；新 CI 尚待运行。

本阶段不是正式 v1.0，不证明完整 MATLAB 兼容或性能优势。后续将以实际 Chromium 验收与截图补齐 N6a7d2。
